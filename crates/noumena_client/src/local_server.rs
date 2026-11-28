//! The in-process local server: the server library running on its own thread.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver};
use std::thread::{self, JoinHandle};

use noumena_server::{
    ServerConfig, ServerStatus, add_status_sender, build_server_app, frame_duration, run_until_exit,
};

/// How often, in ticks, the local server reports its status.
const STATUS_EVERY_N_TICKS: u64 = 6;

/// A server running on a background thread. Stopping it (by `shutdown` or by dropping it)
/// signals the thread and waits for it to finish.
pub struct LocalServer {
    stop: Arc<AtomicBool>,
    statuses: Receiver<ServerStatus>,
    thread: Option<JoinHandle<()>>,
}

impl LocalServer {
    /// Starts a server with `config` on a thread named `noumena-local-server`.
    ///
    /// # Panics
    /// If the operating system cannot create the thread.
    #[must_use]
    pub fn spawn(config: ServerConfig) -> LocalServer {
        let (tx, statuses) = mpsc::channel();
        let stop = Arc::new(AtomicBool::new(false));
        let thread_stop = Arc::clone(&stop);
        let thread = thread::Builder::new()
            .name("noumena-local-server".into())
            .spawn(move || {
                let mut app = build_server_app(&config);
                add_status_sender(&mut app, tx, STATUS_EVERY_N_TICKS);
                run_until_exit(&mut app, frame_duration(config.pacing), &thread_stop);
            })
            .expect("failed to spawn the local server thread");
        LocalServer {
            stop,
            statuses,
            thread: Some(thread),
        }
    }

    /// Drains reported statuses and returns the newest, if any arrived since the last call.
    pub fn latest_status(&mut self) -> Option<ServerStatus> {
        self.statuses.try_iter().last()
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
