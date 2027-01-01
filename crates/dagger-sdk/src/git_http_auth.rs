//! Credentials for Git over HTTP, looked up when the engine needs them.
//!
//! A pipeline can read a private repository, or push to one, without holding its token. The
//! engine asks this process for a credential at the moment the Git server demands one, so a
//! short-lived token is never older than its use, and the pipeline's objects never contain
//! it.
//!
//! [`serve`] answers for a [`SocketListener`]. An operation uses it when it gets a provider
//! for the listener's socket:
//!
//! ```no_run
//! # #[cfg(feature = "gen")]
//! # async fn example() -> Result<(), Box<dyn std::error::Error>> {
//! use dagger_sdk::QueryGitOpts;
//! use dagger_sdk::git_http_auth::{self, Credential};
//! # async fn installation_token() -> Result<String, std::io::Error> { Ok(String::new()) }
//!
//! const REPOSITORY: &str = "https://github.com/example/private.git";
//!
//! let client = dagger_sdk::connect().await?;
//! let query = client.query();
//! let listener = query.socket_listener().await?;
//! let server = git_http_auth::serve(&listener, |request| async move {
//!     if request.url != REPOSITORY {
//!         return Err("no credential for this repository".into());
//!     }
//!     Ok(Credential::new("x-access-token", installation_token().await?))
//! })
//! .await?;
//!
//! let provider = query.git_http_auth_provider(listener.socket());
//! let options = QueryGitOpts::default().with_http_auth_provider(provider.into());
//! let commit = query
//!     .git_opts(REPOSITORY, &options)
//!     .branch("main")
//!     .commit_sha()
//!     .await?;
//! println!("{commit}");
//! server.close().await?;
//! client.close().await?;
//! # Ok(())
//! # }
//! ```
//!
//! # Check every request
//!
//! Whoever has the provider can use it for any remote. Return a credential only for a URL
//! that this program means to allow.
//!
//! # When the engine asks
//!
//! The engine asks when a Git server demands a credential. Public repositories and cached
//! results need none. Each private submodule, and each URL that a fetch is redirected to, is
//! a request of its own. A refusal ends the operation: the engine does not fall back to
//! other credentials. Keep the [`Server`] until the operation has finished, which is when
//! something that needs its result returns.

use std::error::Error;

#[cfg(feature = "gen")]
use crate::SocketListener;
use crate::credentials;
use crate::lifecycle::SessionHandle;
use crate::socket::SocketError;
use crate::stream::{GitCredentialRequest, Handler, Registration};

pub use crate::credentials::{Credential, Server};

/// What the engine needs a credential for.
#[non_exhaustive]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Request {
    /// The remote's URL.
    pub url: String,
}

/// Answers requests for Git credentials with `lookup`, on `listener`'s socket.
///
/// Requests can arrive at the same time, and each calls `lookup` once. The engine waits up
/// to 30 seconds for an answer; when it gives up, the future that `lookup` returned is
/// dropped.
///
/// A token goes in the credential's password. Git servers differ in the username they want
/// beside it, which cannot contain a colon.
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
    let read = |message: GitCredentialRequest| Request { url: message.url };
    let handler = Handler::GitCredentials(credentials::lookup(read, lookup));
    Ok(Server::new(Registration::open(session, id, handler).await?))
}
