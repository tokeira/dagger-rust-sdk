//! Credentials for container registries, looked up when the engine needs them.
//!
//! A pipeline can pull from a private registry, or publish to one, without holding its
//! password. The engine asks this process for a credential at the moment the registry
//! demands one, so a short-lived token is never older than its use, and the pipeline's
//! objects never contain it.
//!
//! [`serve`] answers for a [`SocketListener`]. An operation uses it when it gets a provider
//! for the listener's socket:
//!
//! ```no_run
//! # #[cfg(feature = "gen")]
//! # async fn example() -> Result<(), Box<dyn std::error::Error>> {
//! use dagger_sdk::ContainerFromOpts;
//! use dagger_sdk::registry_auth::{self, Credential};
//! # async fn short_lived_token() -> Result<String, std::io::Error> { Ok(String::new()) }
//!
//! let client = dagger_sdk::connect().await?;
//! let query = client.query();
//! let listener = query.socket_listener().await?;
//! let server = registry_auth::serve(&listener, |request| async move {
//!     if request.host != "registry.example.com" || request.push {
//!         return Err("no credential for this registry".into());
//!     }
//!     Ok(Credential::new("ci", short_lived_token().await?))
//! })
//! .await?;
//!
//! let provider = query.container_registry_auth_provider(listener.socket());
//! let options = ContainerFromOpts::default().with_registry_auth_provider(provider.into());
//! let image = query
//!     .container()
//!     .from_opts("registry.example.com/team/base:v1", &options);
//! println!("{}", image.file("/etc/os-release").contents().await?);
//! server.close().await?;
//! client.close().await?;
//! # Ok(())
//! # }
//! ```
//!
//! Publishing takes the same provider, in
//! [`ContainerPublishOpts`](crate::ContainerPublishOpts).
//!
//! # Check every request
//!
//! Whoever has the provider can use it for any registry. Return a credential only for a
//! host, repository, and direction that this program means to allow.
//!
//! # When the engine asks
//!
//! The engine asks when a registry demands a credential. Public content and cached results
//! need none, and a registry's mirror is asked about under its own host. A refusal ends the
//! operation: the engine does not fall back to other credentials. Keep the [`Server`] until
//! the operation has finished, which is when something that needs its result returns.

use std::error::Error;

#[cfg(feature = "gen")]
use crate::SocketListener;
use crate::credentials;
use crate::lifecycle::SessionHandle;
use crate::socket::SocketError;
use crate::stream::{Handler, Registration, RegistryCredentialRequest};

pub use crate::credentials::{Credential, Server};

/// What the engine needs a credential for.
#[non_exhaustive]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Request {
    /// The registry, with its port if it has one. Docker Hub is `docker.io`.
    pub host: String,
    /// The repository's path on that registry, without a tag.
    pub repository: String,
    /// Whether the operation publishes to the repository. Otherwise it only pulls.
    pub push: bool,
}

/// Answers requests for registry credentials with `lookup`, on `listener`'s socket.
///
/// Requests can arrive at the same time, and each calls `lookup` once. The engine waits up
/// to 30 seconds for an answer; when it gives up, the future that `lookup` returned is
/// dropped.
///
/// An error refuses the request. It goes no further than this process, because its text
/// could contain a secret: the engine reports only that the lookup failed. Log it in
/// `lookup` if it is needed.
///
/// # Errors
///
/// Fails when the engine refuses the registration, for example with [`SocketError::Status`]
/// when something already serves the listener.
#[cfg(feature = "gen")]
pub async fn serve<F, R>(listener: &SocketListener, lookup: F) -> Result<Server, SocketError>
where
    F: Fn(Request) -> R + Send + Sync + 'static,
    R: Future<Output = Result<Credential, Box<dyn Error + Send + Sync>>> + Send + 'static,
{
    let id = listener.id().await?;
    serve_id(&listener.session, id.as_str(), lookup).await
}

pub(crate) async fn serve_id<F, R>(
    session: &SessionHandle,
    id: &str,
    lookup: F,
) -> Result<Server, SocketError>
where
    F: Fn(Request) -> R + Send + Sync + 'static,
    R: Future<Output = Result<Credential, Box<dyn Error + Send + Sync>>> + Send + 'static,
{
    let read = |message: RegistryCredentialRequest| Request {
        host: message.host,
        repository: message.repository,
        push: message.push,
    };
    let handler = Handler::RegistryCredentials(credentials::lookup(read, lookup));
    Ok(Server::new(Registration::open(session, id, handler).await?))
}
