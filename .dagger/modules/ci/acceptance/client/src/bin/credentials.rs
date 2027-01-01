//! Credential acceptance: a private registry and a private Git repository, whose credentials
//! this process gives out when the engine asks.
//!
//! The cases follow `TestRegistryAuthProvider` and `TestHTTPAuthProvider` in
//! core/integration of the target release. Both servers run as services of the session, so
//! neither needs an account anywhere.

use std::error::Error;
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

use dagger_sdk::git_http_auth;
use dagger_sdk::registry_auth::{self, Credential};
use dagger_sdk::{
    Container, ContainerFromOpts, ContainerPublishOpts, Query, QueryError, QueryGitOpts,
    RegistryProtocol,
};

type Outcome = Result<(), Box<dyn Error>>;

/// The registry's one account, as `htpasswd -nbBC 5 ci registry-token` prints it.
const ACCOUNT: &str = "ci:$2y$05$50pmvSMq0fwuBF9k2s46EOMxnkW1o1LKc7wOKJjntzvy5yBfOPTm6";
/// What a refused lookup says, which must stay in this process.
const REASON: &str = "the reason stays here";

#[tokio::main]
async fn main() -> Outcome {
    let client = dagger_sdk::connect().await?;
    let query = client.query();
    let version = query.version().await?;
    let alpine = query.container().from("alpine:3.22");

    // The engine asks for no credential for what it has from an earlier run.
    let run = SystemTime::now()
        .duration_since(UNIX_EPOCH)?
        .as_nanos()
        .to_string();
    registry(&query, &alpine, &run).await?;
    git(&query, &alpine, &run).await?;

    client.close().await?;
    println!("ACCEPTANCE-CREDENTIALS-OK {version}");
    Ok(())
}

/// Checks that an operation failed because the lookup did, without the lookup's reason.
fn refused<T>(case: &str, outcome: Result<T, QueryError>) -> Outcome {
    let error = match outcome {
        Ok(_) => return Err(format!("{case}: succeeded").into()),
        Err(error) => format!("{error} {error:?}"),
    };
    if error.contains("credential lookup failed") && !error.contains(REASON) {
        Ok(())
    } else {
        Err(format!("{case}: failed with {error}").into())
    }
}

/// An image is published and pulled with credentials that only this process holds.
async fn registry(query: &Query, alpine: &Container, run: &str) -> Outcome {
    let service = query
        .container()
        .from("registry:2")
        .with_new_file("/auth", ACCOUNT)
        .with_env_variable("REGISTRY_AUTH", "htpasswd")
        .with_env_variable("REGISTRY_AUTH_HTPASSWD_REALM", "acceptance")
        .with_env_variable("REGISTRY_AUTH_HTPASSWD_PATH", "/auth")
        .with_exposed_port(5000)
        .as_service();
    let asked = Arc::new(Mutex::new(Vec::new()));
    let listener = query.socket_listener().await?;
    let server = registry_auth::serve(&listener, {
        let asked = Arc::clone(&asked);
        move |request| {
            let allowed = request.host == "registry.test:5000" && request.repository == "team/app";
            if let Ok(mut asked) = asked.lock() {
                asked.push((request.repository, request.push));
            }
            async move {
                if allowed {
                    Ok(Credential::new("ci", "registry-token"))
                } else {
                    Err(REASON.into())
                }
            }
        }
    })
    .await?;
    let provider = query.container_registry_auth_provider(listener.socket());

    let expected = format!("from a private registry in run {run}");
    let image = alpine.with_new_file("/greeting", expected.as_str());
    let publish = ContainerPublishOpts::default()
        .with_registry_service(service.clone().into())
        .with_protocol(RegistryProtocol::Http);
    let authorized = publish
        .clone()
        .with_registry_auth_provider(provider.clone().into());
    let address = "registry.test:5000/team/app:v1";
    if image.publish_opts(address, &publish).await.is_ok() {
        return Err("the registry took an image without a credential".into());
    }
    let published = image.publish_opts(address, &authorized).await?;
    refused(
        "publishing to another repository",
        image
            .publish_opts("registry.test:5000/team/other:v1", &authorized)
            .await,
    )?;

    let pull = ContainerFromOpts::default()
        .with_registry_service(service.into())
        .with_protocol(RegistryProtocol::Http)
        .with_registry_auth_provider(provider.into());
    let greeting = query
        .container()
        .from_opts(published, &pull)
        .file("/greeting")
        .contents()
        .await?;
    if greeting != expected {
        return Err(format!("the pulled image has {greeting:?}").into());
    }
    server.close().await?;

    let asked = asked.lock().map_err(|_| "a lookup panicked")?;
    for expected in [
        ("team/app", true),
        ("team/other", true),
        ("team/app", false),
    ] {
        let found = asked
            .iter()
            .any(|(repository, push)| (repository.as_str(), *push) == expected);
        if !found {
            return Err(format!("no lookup for {expected:?} in {asked:?}").into());
        }
    }
    Ok(())
}

/// A repository is read with a credential that only this process holds.
async fn git(query: &Query, alpine: &Container, run: &str) -> Outcome {
    let commands = "set -e
        git init -q -b main /work
        cd /work
        echo 'from a private repository' > greeting
        git add greeting
        git -c user.name=acceptance -c user.email=acceptance@localhost commit -q -m greeting
        git clone -q --bare /work /srv/app.git
        git -C /srv/app.git update-server-info";
    let repositories = alpine
        .with_exec(vec!["apk", "add", "-q", "git"])
        .with_exec(vec!["sh", "-c", commands])
        .directory("/srv");
    let service = alpine
        .with_exec(vec!["apk", "add", "-q", "busybox-extras"])
        .with_directory("/srv", repositories)
        .with_new_file("/httpd.conf", "/:app:git-token\n")
        // The server's name, and so the repository's URL, follows from its container.
        .with_env_variable("ACCEPTANCE_RUN", run)
        .with_exposed_port(80)
        .with_default_args(vec!["httpd", "-f", "-h", "/srv", "-c", "/httpd.conf"])
        .as_service();
    let url = format!("http://{}/app.git", service.hostname().await?);

    let listener = query.socket_listener().await?;
    let server = git_http_auth::serve(&listener, {
        let allowed = url.clone();
        move |request| {
            let allowed = request.url == allowed;
            async move {
                if allowed {
                    Ok(Credential::new("app", "git-token"))
                } else {
                    Err(REASON.into())
                }
            }
        }
    })
    .await?;
    let denying = query.socket_listener().await?;
    let _denying = git_http_auth::serve(&denying, |_| async { Err(REASON.into()) }).await?;

    let anonymous = QueryGitOpts::default().with_experimental_service_host(service.into());
    let with = |socket| {
        let provider = query.git_http_auth_provider(socket);
        anonymous.clone().with_http_auth_provider(provider.into())
    };
    let commit = |options: &QueryGitOpts| query.git_opts(url.as_str(), options).branch("main");
    if commit(&anonymous).commit_sha().await.is_ok() {
        return Err("the Git server answered without a credential".into());
    }
    refused(
        "a denied lookup",
        commit(&with(denying.socket())).commit_sha().await,
    )?;
    let greeting = commit(&with(listener.socket()))
        .tree()
        .file("greeting")
        .contents()
        .await?;
    if greeting != "from a private repository\n" {
        return Err(format!("the repository has {greeting:?}").into());
    }
    server.close().await?;
    Ok(())
}
