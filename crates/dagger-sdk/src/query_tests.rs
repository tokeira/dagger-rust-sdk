//! Shared-session query tests keep recording machinery inside the crate boundary.

use std::error::Error;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use async_trait::async_trait;
use proptest::prelude::*;

use crate::config::ClientConfig;
use crate::connection::{EngineConnection, EngineConnectionError, EngineConnectionErrorKind};
use crate::errors::{QueryError, RequestError};
use crate::graphql::{GraphQlError, RawRequest, RawResponse, ResponseData};
use crate::runtime_errors::ExecError;
use crate::test_support::proptest_config;

#[derive(Clone, Default)]
struct QueryProbe {
    calls: Arc<AtomicUsize>,
    active: Arc<AtomicUsize>,
    peak: Arc<AtomicUsize>,
    overlap_barrier: Option<Arc<tokio::sync::Barrier>>,
}

impl QueryProbe {
    fn requiring_overlap(parties: usize) -> Self {
        Self {
            overlap_barrier: Some(Arc::new(tokio::sync::Barrier::new(parties))),
            ..Self::default()
        }
    }
}

#[async_trait]
impl EngineConnection for QueryProbe {
    async fn execute(&self, _request: RawRequest) -> Result<RawResponse, EngineConnectionError> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        let active = self.active.fetch_add(1, Ordering::SeqCst) + 1;
        self.peak.fetch_max(active, Ordering::SeqCst);
        if let Some(barrier) = &self.overlap_barrier {
            // A scheduler may immediately repoll after yield_now. The barrier makes
            // overlap a fixture invariant instead of a wall-clock or fairness guess.
            barrier.wait().await;
        }
        tokio::task::yield_now().await;
        self.active.fetch_sub(1, Ordering::SeqCst);
        Ok(RawResponse::new(ResponseData::Value(
            serde_json::json!({"version": "v1.0.0"}),
        )))
    }

    async fn close(&self) -> Result<(), EngineConnectionError> {
        Ok(())
    }

    fn abort(&self) {}
}

/// Answers every request alike.
struct StaticReply(Result<RawResponse, EngineConnectionError>);

#[async_trait]
impl EngineConnection for StaticReply {
    async fn execute(&self, _request: RawRequest) -> Result<RawResponse, EngineConnectionError> {
        self.0.clone()
    }

    async fn close(&self) -> Result<(), EngineConnectionError> {
        Ok(())
    }

    fn abort(&self) {}
}

async fn client_with(probe: impl EngineConnection) -> crate::Client {
    let config = ClientConfig::builder()
        .connection(Box::new(probe))
        .build()
        .expect("valid explicit connection");
    crate::connect_with(config)
        .await
        .expect("explicit connection bypasses source discovery")
}

// Dagger's Go SDK classifies the same table in TestGraphQLErrorsPreserveMessagesAndStatus.
#[tokio::test]
async fn graphql_errors_are_classified_alike_whatever_their_http_status() {
    const MESSAGE: &str = "loading workspace: module \"legacy\" needs migration";
    for status in [None, Some(422), Some(500), Some(503)] {
        for exec in [false, true] {
            let name = format!("status={status:?} exec={exec}");
            let extensions = if exec {
                serde_json::json!({
                    "_type": "EXEC_ERROR", "exitCode": 17, "cmd": ["false"],
                    "stdout": "out\n", "stderr": "err\n",
                })
            } else {
                serde_json::json!({ "code": "WORKSPACE_ERROR" })
            };
            let sent = RawResponse::new(ResponseData::Null).with_errors(vec![
                GraphQlError::new(MESSAGE)
                    .with_extensions(extensions.as_object().expect("an object").clone()),
            ]);
            let client = client_with(StaticReply(match status {
                None => Ok(sent.clone()),
                Some(status) => Err(EngineConnectionError::with_http_response(
                    status,
                    Some(sent.clone()),
                )),
            }))
            .await;

            let error = client.query().version().await.expect_err(&name);
            match &error {
                QueryError::GraphQl { response } if !exec => assert_eq!(response, &sent, "{name}"),
                QueryError::Exec { error, response } if exec => {
                    assert_eq!(response, &sent, "{name}");
                    assert_eq!(error.exit_code(), Some(17), "{name}");
                    assert_eq!(error.stderr(), Some("err\n"), "{name}");
                }
                other => panic!("{name}: unexpected error {other:?}"),
            }
            assert_eq!(crate::ModuleError::from(error).message(), MESSAGE, "{name}");

            // A raw request reports what the connection did, the HTTP status included.
            let raw = client.execute(RawRequest::new("{version}")).await;
            match (raw, status) {
                (Ok(response), None) => assert_eq!(response, sent, "{name}"),
                (Err(RequestError::Connection(failure)), Some(status)) => {
                    assert_eq!(failure.http_status(), Some(status), "{name}");
                    assert_eq!(failure.raw_response(), Some(&sent), "{name}");
                }
                (other, _) => panic!("{name}: unexpected raw outcome {other:?}"),
            }
        }
    }
}

// A `main` that returns an error prints its `Debug`, and most programs print its chain.
// Both give the engine's reason, and neither the failed command's output.
#[test]
fn a_query_error_prints_the_engine_message_and_not_the_command_output() {
    const MESSAGE: &str = "loading workspace: module legacy needs migration";
    let response = |extensions: serde_json::Value| {
        RawResponse::new(ResponseData::Null).with_errors(vec![
            GraphQlError::new(MESSAGE)
                .with_extensions(extensions.as_object().expect("an object").clone()),
            GraphQlError::new("a second error"),
        ])
    };
    let graphql = QueryError::GraphQl {
        response: response(serde_json::json!({ "code": "WORKSPACE_ERROR" })),
    };
    let failed = response(serde_json::json!({
        "_type": "EXEC_ERROR", "exitCode": 17, "cmd": ["false"],
        "stdout": "captured-stdout", "stderr": "captured-stderr",
    }));
    let exec = QueryError::Exec {
        error: ExecError::from_response(&failed).expect("an execution failure"),
        response: failed,
    };

    assert_eq!(graphql.to_string(), MESSAGE);
    assert_eq!(
        exec.source().map(ToString::to_string).as_deref(),
        Some(MESSAGE)
    );
    for error in [graphql, exec] {
        let debug = format!("{error:?}");
        assert!(debug.contains(MESSAGE), "{debug}");
        assert!(!debug.contains("captured-"), "{debug}");
    }
}

#[test]
fn a_graphql_error_without_errors_still_has_a_message() {
    let error = QueryError::GraphQl {
        response: RawResponse::new(ResponseData::Null),
    };

    assert_eq!(error.to_string(), "the engine returned GraphQL errors");
}

#[tokio::test]
async fn an_http_failure_without_graphql_errors_stays_a_connection_failure() {
    for response in [None, Some(RawResponse::new(ResponseData::Null))] {
        let client = client_with(StaticReply(Err(EngineConnectionError::with_http_response(
            503,
            response.clone(),
        ))))
        .await;

        let error = client.query().version().await.expect_err("HTTP failure");

        let QueryError::Request(RequestError::Connection(failure)) = error else {
            panic!("unexpected error {error:?}");
        };
        assert_eq!(failure.kind(), EngineConnectionErrorKind::HttpStatus);
        assert_eq!(failure.http_status(), Some(503));
        assert_eq!(failure.raw_response(), response.as_ref());
    }
}

proptest! {
    #![proptest_config(proptest_config())]

    // Invariant: every derived public handle remains a lease on the original session.
    #[test]
    fn handles_share_exactly_one_session(
        client_clones in 0_usize..16,
        builder_clones in 0_usize..16,
        generated_derivations in 0_usize..16,
        drop_prefix in 0_usize..16,
    ) {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .expect("test runtime");
        runtime.block_on(async move {
            let probe = QueryProbe::default();
            let client = client_with(probe.clone()).await;
            let identity = client.session_identity();

            let mut clients = (0..client_clones)
                .map(|_| client.clone())
                .collect::<Vec<_>>();
            let mut builders = (0..builder_clones)
                .map(|_| client.query_builder())
                .collect::<Vec<_>>();
            let roots = (0..generated_derivations)
                .map(|_| client.query())
                .collect::<Vec<_>>();
            let containers = roots.iter().map(crate::Query::container).collect::<Vec<_>>();

            prop_assert!(clients.iter().all(|value| value.session_identity() == identity));
            prop_assert!(builders.iter().all(|value| value.session_identity() == identity));
            prop_assert!(roots.iter().all(|value| value.session.identity() == identity));
            prop_assert!(containers.iter().all(|value| value.session.identity() == identity));
            prop_assert_eq!(probe.calls.load(Ordering::SeqCst), 0);

            let client_drop = drop_prefix.min(clients.len());
            clients.drain(..client_drop);
            let builder_drop = drop_prefix.min(builders.len());
            builders.drain(..builder_drop);
            let value: String = client
                .query_builder()
                .select("version")
                .execute()
                .await
                .expect("remaining lease executes");
            prop_assert_eq!(value, "v1.0.0");
            prop_assert_eq!(probe.calls.load(Ordering::SeqCst), 1);
            client.close().await.expect("probe close");
            Ok(())
        })?;
    }

    // Invariant: raw, generated, and compositional requests meet at one concurrent executor.
    #[test]
    fn every_query_surface_uses_the_same_session_concurrently(
        raw_count in 1_usize..8,
        generated_count in 1_usize..8,
        compositional_count in 1_usize..8,
    ) {
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .enable_all()
            .build()
            .expect("test runtime");
        runtime.block_on(async move {
            let total = raw_count + generated_count + compositional_count;
            let probe = QueryProbe::requiring_overlap(total);
            let client = client_with(probe.clone()).await;

            let document = client
                .query_builder()
                .select("version")
                .document()
                .await
                .expect("pure query construction");
            prop_assert_eq!(document, "query{version}");
            prop_assert_eq!(probe.calls.load(Ordering::SeqCst), 0);

            let mut tasks = Vec::new();
            for _ in 0..raw_count {
                let lease = client.clone();
                tasks.push(tokio::spawn(async move {
                    lease
                        .execute(RawRequest::new("query{version}"))
                        .await
                        .map(|_| ())
                        .map_err(|_| ())
                }));
            }
            for _ in 0..generated_count {
                let root = client.query();
                tasks.push(tokio::spawn(async move {
                    root.version().await.map(|_: String| ()).map_err(|_| ())
                }));
            }
            for _ in 0..compositional_count {
                let builder = client.query_builder().select("version");
                tasks.push(tokio::spawn(async move {
                    builder.execute::<String>().await.map(|_| ()).map_err(|_| ())
                }));
            }
            for task in tasks {
                task.await.expect("query task").expect("query succeeds");
            }

            prop_assert_eq!(probe.calls.load(Ordering::SeqCst), total);
            prop_assert!(probe.peak.load(Ordering::SeqCst) > 1);
            client.close().await.expect("probe close");
            Ok(())
        })?;
    }
}

/// A connection answering every request with one canned payload — the wire
/// shapes under test are the fixture, not the transport.
#[derive(Clone)]
struct CannedWire {
    payload: serde_json::Value,
}

#[async_trait]
impl EngineConnection for CannedWire {
    async fn execute(&self, _request: RawRequest) -> Result<RawResponse, EngineConnectionError> {
        Ok(RawResponse::new(ResponseData::Value(self.payload.clone())))
    }

    async fn close(&self) -> Result<(), EngineConnectionError> {
        Ok(())
    }

    fn abort(&self) {}
}

async fn canned_client(payload: serde_json::Value) -> crate::Client {
    let config = ClientConfig::builder()
        .connection(Box::new(CannedWire { payload }))
        .build()
        .expect("valid explicit connection");
    crate::connect_with(config)
        .await
        .expect("explicit connection bypasses source discovery")
}

// `Void` carries no value: JSON null (its prescribed encoding) and `{}` (the
// encoding upstream engines emit for a non-null `Void`) both decode, and every
// other shape refuses loudly.
#[cfg(feature = "gen")]
#[test]
fn void_results_decode_null_or_empty_object_and_refuse_every_other_shape() {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("test runtime");
    runtime.block_on(async {
        for accepted in [serde_json::Value::Null, serde_json::json!({})] {
            let client = canned_client(serde_json::json!({
                "container": {"from": {"exportImage": accepted}}
            }))
            .await;
            client
                .query()
                .container()
                .from("alpine:3.22")
                .export_image("void-wire:probe")
                .await
                .expect("a valueless void result decodes");
            client.close().await.expect("close");
        }

        for refused in [
            serde_json::json!({"unexpected": true}),
            serde_json::json!("done"),
            serde_json::json!(0),
        ] {
            let client = canned_client(serde_json::json!({
                "container": {"from": {"exportImage": refused}}
            }))
            .await;
            let error = client
                .query()
                .container()
                .from("alpine:3.22")
                .export_image("void-wire:probe")
                .await
                .expect_err("a void result carrying a value refuses");
            assert!(
                matches!(error, crate::QueryError::Decode(_)),
                "unexpected error class: {error:?}"
            );
            client.close().await.expect("close");
        }
    });
}
