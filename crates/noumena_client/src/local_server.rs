//! The in-process local server: the server library running on its own thread.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, SendError, Sender};
use std::thread::{self, JoinHandle};

use noumena_server::{
    ClientMessage, ServerConfig, ServerMessage, ServerStatus, add_protocol,
    build_configured_server_app, frame_duration, run_until_exit,
};

/// A server running on a background thread. Stopping it (by `shutdown` or by dropping it)
/// signals the thread and waits for it to finish.
pub struct LocalServer {
    stop: Arc<AtomicBool>,
    tx: Sender<ClientMessage>,
    rx: Receiver<ServerMessage>,
    pending: Vec<ServerMessage>,
    thread: Option<JoinHandle<()>>,
}

impl LocalServer {
    /// Starts a server with `config` on a thread named `noumena-local-server`.
    ///
    /// # Panics
    /// If the operating system cannot create the thread.
    #[must_use]
    pub fn spawn(config: ServerConfig) -> LocalServer {
        let (tx, commands) = mpsc::channel();
        let (messages, rx) = mpsc::channel();
        let stop = Arc::new(AtomicBool::new(false));
        let thread_stop = Arc::clone(&stop);
        let thread = thread::Builder::new()
            .name("noumena-local-server".into())
            .spawn(move || {
                if thread_stop.load(Ordering::Relaxed) {
                    return;
                }
                let mut app = match build_configured_server_app(&config) {
                    Ok(app) => app,
                    Err(error) => {
                        let _ = messages.send(ServerMessage::CommandRejected(error));
                        return;
                    }
                };
                if thread_stop.load(Ordering::Relaxed) {
                    return;
                }
                add_protocol(&mut app, commands, messages);
                run_until_exit(&mut app, frame_duration(config.pacing), &thread_stop);
            })
            .expect("failed to spawn the local server thread");
        LocalServer {
            stop,
            tx,
            rx,
            pending: Vec::new(),
            thread: Some(thread),
        }
    }

    /// Queues a message to be processed on the next server update.
    pub fn send(&self, message: ClientMessage) -> Result<(), SendError<ClientMessage>> {
        self.tx.send(message)
    }

    /// All messages received since the last drain, in delivery order.
    pub fn drain(&mut self) -> Vec<ServerMessage> {
        let mut messages = std::mem::take(&mut self.pending);
        messages.extend(self.rx.try_iter());
        messages
    }

    /// Returns the newest status and keeps other messages queued for `drain`.
    pub fn latest_status(&mut self) -> Option<ServerStatus> {
        let mut latest = None;
        for message in self.rx.try_iter() {
            match message {
                ServerMessage::Status(status) => latest = Some(status),
                other => self.pending.push(other),
            }
        }
        latest
    }

    /// Stops the server and waits for its thread. Returns the thread's panic, if any.
    pub fn shutdown(mut self) -> thread::Result<()> {
        self.stop_and_join()
    }

    fn stop_and_join(&mut self) -> thread::Result<()> {
        self.stop.store(true, Ordering::Relaxed);
        self.thread.take().map_or(Ok(()), JoinHandle::join)
    }
}

impl Drop for LocalServer {
    fn drop(&mut self) {
        let _ = self.stop_and_join();
    }
}
