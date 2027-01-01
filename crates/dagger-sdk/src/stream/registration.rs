//! A listener that this process serves.

use std::future;
use std::sync::{Arc, OnceLock};

use futures::{StreamExt, stream};
use tokio::sync::oneshot;
use tokio::task::JoinHandle;

use super::protocol::{ListenRequest, Listening, listen_path};
use super::{Call, Handler, protocol_violation};
use crate::lifecycle::SessionHandle;
use crate::socket::SocketError;

/// Routes the engine's calls for one listener to a handler until it is closed or dropped.
pub(crate) struct Registration {
    release: oneshot::Sender<()>,
    ended: JoinHandle<Result<(), SocketError>>,
    failure: Arc<OnceLock<SocketError>>,
    session: SessionHandle,
}

impl Registration {
    /// Returns once the engine sends calls for the listener `id` to `handler`.
    pub(crate) async fn open(
        session: &SessionHandle,
        id: &str,
        handler: Handler,
    ) -> Result<Self, SocketError> {
        Self::register(session, id, handler)
            .await
            .map_err(|error| session.stream_error(error))
    }

    async fn register(
        session: &SessionHandle,
        id: &str,
        handler: Handler,
    ) -> Result<Self, SocketError> {
        let streams = session.streams()?;
        let reverse = streams.reverse().await?;
        let route = reverse.route(id, handler)?;
        let (release, released) = oneshot::channel::<()>();
        let request = ListenRequest {
            listener_id: id.to_owned(),
            server_id: reverse.id().to_owned(),
        };
        // The engine keeps the registration for as long as this stream is open.
        let requests = stream::once(future::ready(request))
            .chain(stream::once(released).filter_map(|_| future::ready(None)));
        let Call {
            incoming: mut answers,
            link,
            ..
        } = streams
            .call::<_, Listening>(listen_path(), None, requests)
            .await?;
        match answers.message().await {
            Ok(Some(_)) => {}
            Ok(None) => return Err(protocol_violation()),
            Err(status) => return Err(SocketError::from_status(status)),
        }

        let failure = Arc::new(OnceLock::new());
        let ended = tokio::spawn({
            let failure = Arc::clone(&failure);
            async move {
                let _link = link;
                let outcome = match answers.message().await {
                    Ok(_) => Ok(()),
                    Err(status) => Err(SocketError::from_status(status)),
                };
                if let Err(error) = &outcome {
                    let _ = failure.set(error.clone());
                }
                // Drops the handler, whose user then finds the failure already recorded.
                drop(route);
                outcome
            }
        });
        Ok(Self {
            release,
            ended,
            failure,
            session: session.clone(),
        })
    }

    pub(crate) fn session(&self) -> &SessionHandle {
        &self.session
    }

    pub(crate) fn is_serving(&self) -> bool {
        !self.ended.is_finished()
    }

    /// Why the handler gets no more calls.
    pub(crate) fn end(&self) -> SocketError {
        let error = self.failure.get().cloned();
        self.session
            .stream_error(error.unwrap_or(SocketError::ListenerClosed))
    }

    /// Ends the registration, and waits until the engine has released the listener.
    pub(crate) async fn close(self) -> Result<(), SocketError> {
        drop(self.release);
        match self.ended.await {
            Ok(outcome) => outcome.map_err(|error| self.session.stream_error(error)),
            // The runtime is shutting down.
            Err(_) => Err(SocketError::ListenerClosed),
        }
    }
}
