//! Credential lookups, asked for as the engine asks.
//!
//! The cases follow `router_test.go` in engine/session/sockets, and add what the
//! application sees of a refusal, an abandoned lookup, and the end of a server.

use std::error::Error;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use prost::Message;
use tokio::sync::oneshot;
use tonic::codegen::http::uri::PathAndQuery;
use tonic::{Code, Request, Status};
use tonic_prost::ProstCodec;

use crate::credentials::Credential;
use crate::socket::listen_id;
use crate::socket_tests::{Engine, assert_status, within};
use crate::stream::{CredentialReply, GitCredentialRequest, RegistryCredentialRequest};
use crate::{git_http_auth, registry_auth};

const REGISTRY: &str = "/dagger.registry.v1.ContainerRegistryAuth/GetRegistryCredential";
const GIT: &str = "/dagger.git.v1.GitHTTPAuth/GetGitCredential";

type Found = Result<Credential, Box<dyn Error + Send + Sync>>;

/// Asks the process that serves `listener` for a credential.
async fn ask<M: Message + 'static>(
    engine: &Engine,
    path: &'static str,
    listener: &str,
    message: M,
) -> Result<CredentialReply, Status> {
    let channel = engine
        .listeners
        .lock()
        .expect("lock")
        .get(listener)
        .cloned();
    let mut client = tonic::client::Grpc::new(channel.expect("a served listener"));
    client.ready().await.expect("an open connection");
    let mut request = Request::new(message);
    let id = listener.parse().expect("an ASCII ID");
    request.metadata_mut().insert("dagger-object-id", id);
    let codec = ProstCodec::<M, CredentialReply>::default();
    let answer = client.unary(request, PathAndQuery::from_static(path), codec);
    Ok(within(answer).await?.into_inner())
}

fn pull(repository: &str) -> RegistryCredentialRequest {
    RegistryCredentialRequest {
        host: "registry.example:5000".to_owned(),
        repository: repository.to_owned(),
        push: false,
    }
}

fn remote(url: &str) -> GitCredentialRequest {
    GitCredentialRequest {
        url: url.to_owned(),
    }
}

fn assert_refused(outcome: Result<CredentialReply, Status>) {
    let status = outcome.expect_err("a refusal");
    assert_eq!(
        (status.code(), status.message()),
        (Code::PermissionDenied, "credential lookup failed")
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn a_registry_lookup_sees_the_destination_and_decides() {
    let engine = Engine::idle().await;
    let session = engine.session();
    let asked = Arc::new(Mutex::new(Vec::new()));
    let log = Arc::clone(&asked);
    let server = registry_auth::serve_id(&session, "registry", move |request| {
        log.lock().expect("lock").push(request.clone());
        async move {
            match request.repository.as_str() {
                "team/app" => Ok(Credential::new("ci", "token")),
                "team/empty" => Ok(Credential::new("ci", "")),
                _ => Err("the vault's password is hunter2".into()),
            }
        }
    })
    .await
    .expect("served");

    let push = RegistryCredentialRequest {
        push: true,
        ..pull("team/app")
    };
    let answer = ask(&engine, REGISTRY, "registry", push)
        .await
        .expect("a credential");
    assert_eq!(
        (answer.username.as_str(), answer.password.as_str()),
        ("ci", "token")
    );
    assert_refused(ask(&engine, REGISTRY, "registry", pull("team/empty")).await);
    assert_refused(ask(&engine, REGISTRY, "registry", pull("other")).await);

    let request = |repository: &str, push| registry_auth::Request {
        host: "registry.example:5000".to_owned(),
        repository: repository.to_owned(),
        push,
    };
    assert_eq!(
        *asked.lock().expect("lock"),
        [
            request("team/app", true),
            request("team/empty", false),
            request("other", false)
        ]
    );
    within(server.close()).await.expect("released");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_git_lookup_sees_the_remote_and_decides() {
    let engine = Engine::idle().await;
    let session = engine.session();
    let server = git_http_auth::serve_id(&session, "git", |request| async move {
        if request.url == "https://git.example/team/app.git" {
            Ok(Credential::new("app", "token"))
        } else {
            Err("the vault's password is hunter2".into())
        }
    })
    .await
    .expect("served");

    let answer = ask(
        &engine,
        GIT,
        "git",
        remote("https://git.example/team/app.git"),
    )
    .await
    .expect("a credential");
    assert_eq!(
        (answer.username.as_str(), answer.password.as_str()),
        ("app", "token")
    );
    assert_refused(ask(&engine, GIT, "git", remote("https://git.example/other.git")).await);
    within(server.close()).await.expect("released");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_listener_answers_only_in_its_own_protocol() {
    let engine = Engine::idle().await;
    let session = engine.session();
    let found = || Ok(Credential::new("app", "token"));
    let _registry = registry_auth::serve_id(&session, "registry", move |_| async move { found() })
        .await
        .expect("served");
    let _git = git_http_auth::serve_id(&session, "git", move |_| async move { found() })
        .await
        .expect("served");
    let _socket = listen_id(&session, "socket").await.expect("served");

    for listener in ["git", "socket"] {
        let refused = ask(&engine, REGISTRY, listener, pull("team/app"))
            .await
            .expect_err("another protocol");
        assert_eq!(
            (refused.code(), refused.message()),
            (
                Code::Unimplemented,
                "listener does not serve ContainerRegistryAuth"
            )
        );
    }
    for listener in ["registry", "socket"] {
        let refused = ask(
            &engine,
            GIT,
            listener,
            remote("https://git.example/app.git"),
        )
        .await
        .expect_err("another protocol");
        assert_eq!(
            (refused.code(), refused.message()),
            (Code::Unimplemented, "listener does not serve GitHTTPAuth")
        );
    }
    for listener in ["registry", "git"] {
        let refused = within(engine.connect(listener))
            .await
            .expect_err("not a socket server");
        assert_eq!(
            (refused.code(), refused.message()),
            (Code::Unavailable, "native socket: no server")
        );
    }
}

/// Reports when it is dropped.
struct Dropped(Option<oneshot::Sender<()>>);

impl Drop for Dropped {
    fn drop(&mut self) {
        if let Some(sender) = self.0.take() {
            let _ = sender.send(());
        }
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_slow_lookup_blocks_no_other_and_ends_when_the_engine_gives_up() {
    let engine = Engine::idle().await;
    let session = engine.session();
    let (started, starting) = oneshot::channel();
    let (dropped, dropping) = oneshot::channel();
    let slow = Mutex::new(Some((started, Dropped(Some(dropped)))));
    let _server = git_http_auth::serve_id(&session, "git", move |request| {
        let slow = (request.url == "slow")
            .then(|| slow.lock().expect("lock").take())
            .flatten();
        async move {
            if let Some((started, _held)) = slow {
                let _ = started.send(());
                std::future::pending::<()>().await;
            }
            Ok(Credential::new("app", "token"))
        }
    })
    .await
    .expect("served");

    let asking = tokio::spawn({
        let engine = engine.clone();
        async move { ask(&engine, GIT, "git", remote("slow")).await }
    });
    within(starting).await.expect("the lookup started");
    ask(&engine, GIT, "git", remote("quick"))
        .await
        .expect("a credential");
    asking.abort();
    within(dropping).await.expect("the lookup was dropped");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_listener_has_one_server_at_a_time() {
    let engine = Engine::idle().await;
    let session = engine.session();
    let served = AtomicUsize::new(0);
    let serve = || {
        let password = format!("token-{}", served.fetch_add(1, Ordering::Relaxed));
        registry_auth::serve_id(&session, "registry", move |_| {
            let found: Found = Ok(Credential::new("ci", password.clone()));
            async move { found }
        })
    };

    let first = serve().await.expect("served");
    let error = serve().await.expect_err("a second server");
    assert_status(&error, Code::AlreadyExists, "socket already has a listener");
    within(first.close()).await.expect("released");

    let third = serve().await.expect("served again");
    let answer = ask(&engine, REGISTRY, "registry", pull("team/app"))
        .await
        .expect("a credential");
    assert_eq!(answer.password, "token-2");

    drop(third);
    let released = async {
        while engine
            .listeners
            .lock()
            .expect("lock")
            .contains_key("registry")
        {
            tokio::task::yield_now().await;
        }
    };
    within(released).await;
}

#[test]
fn credentials_are_never_formatted() {
    let credential = Credential::new("ci-user", "hunter2");
    let reply = CredentialReply {
        username: "ci-user".to_owned(),
        password: "hunter2".to_owned(),
    };
    for shown in [format!("{credential:?}"), format!("{reply:?}")] {
        assert!(
            !shown.contains("hunter2") && !shown.contains("ci-user"),
            "{shown}"
        );
    }
}
