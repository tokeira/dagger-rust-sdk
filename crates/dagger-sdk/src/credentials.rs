//! What the two credential servers have in common.

use std::error::Error;
use std::fmt;
use std::sync::Arc;

use futures::FutureExt;

use crate::socket::SocketError;
use crate::stream::{CredentialReply, Lookup, Registration};

/// A username, and the password or token that goes with it.
///
/// Its `Debug` form shows neither.
#[derive(Clone)]
pub struct Credential {
    username: String,
    password: String,
}

impl Credential {
    /// Makes a credential. An empty password refuses the request, as an error does.
    #[must_use]
    pub fn new(username: impl Into<String>, password: impl Into<String>) -> Self {
        Self {
            username: username.into(),
            password: password.into(),
        }
    }
}

impl fmt::Debug for Credential {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("Credential([REDACTED])")
    }
}

/// Answers the engine's requests for credentials until it is closed or dropped.
///
/// Keep it until the operations that use it have finished. It keeps the client's session
/// open, as every generated handle does.
#[must_use = "dropping the server stops it"]
pub struct Server {
    registration: Registration,
}

impl Server {
    pub(crate) const fn new(registration: Registration) -> Self {
        Self { registration }
    }

    /// Stops answering, and waits until the engine has released the listener.
    ///
    /// After this, the listener can be served again. Lookups already started continue.
    ///
    /// # Errors
    ///
    /// Fails when the engine did not confirm the release.
    pub async fn close(self) -> Result<(), SocketError> {
        self.registration.close().await
    }
}

impl fmt::Debug for Server {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Server")
            .field("serving", &self.registration.is_serving())
            .finish_non_exhaustive()
    }
}

/// Adapts the application's lookup to the wire. `read` turns a message into its request.
pub(crate) fn lookup<M, Q, F, R>(read: fn(M) -> Q, lookup: F) -> Lookup<M>
where
    M: 'static,
    Q: 'static,
    F: Fn(Q) -> R + Send + Sync + 'static,
    R: Future<Output = Result<Credential, Box<dyn Error + Send + Sync>>> + Send + 'static,
{
    Arc::new(move |message| {
        lookup(read(message))
            .map(|found| {
                let credential = found.ok()?;
                (!credential.password.is_empty()).then_some(CredentialReply {
                    username: credential.username,
                    password: credential.password,
                })
            })
            .boxed()
    })
}
