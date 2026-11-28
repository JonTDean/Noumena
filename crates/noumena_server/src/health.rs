//! A minimal HTTP health endpoint for container and Kubernetes probes, and the client the
//! `healthcheck` subcommand uses.

use std::fmt;
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

/// Serves `HTTP/1.1 200 OK` with body `ok tick=<n>` to every request, on its own thread.
/// Returns the bound address (useful when `addr` has port 0).
pub fn spawn_health_server(addr: SocketAddr, tick: Arc<AtomicU64>) -> std::io::Result<SocketAddr> {
    let listener = TcpListener::bind(addr)?;
    let bound = listener.local_addr()?;
    std::thread::Builder::new()
        .name("noumena-health".into())
        .spawn(move || {
            for stream in listener.incoming().flatten() {
                let _ = respond(stream, tick.load(Ordering::Relaxed));
            }
        })?;
    Ok(bound)
}

fn respond(mut stream: TcpStream, tick: u64) -> std::io::Result<()> {
    stream.set_read_timeout(Some(Duration::from_secs(2)))?;
    let mut request = [0u8; 1024];
    let _ = stream.read(&mut request)?;
    let body = format!("ok tick={tick}\n");
    let head = "HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nConnection: close";
    write!(
        stream,
        "{head}\r\nContent-Length: {}\r\n\r\n{body}",
        body.len()
    )
}

#[derive(Debug)]
pub enum HealthError {
    Io(std::io::Error),
    BadResponse(String),
}

impl fmt::Display for HealthError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(e) => write!(f, "health check failed: {e}"),
            Self::BadResponse(r) => write!(f, "unexpected health response: {r:?}"),
        }
    }
}

impl std::error::Error for HealthError {}

/// Requests the health endpoint at `addr` and returns the tick it reports.
pub fn probe_health(addr: SocketAddr, timeout: Duration) -> Result<u64, HealthError> {
    let mut stream = TcpStream::connect_timeout(&addr, timeout).map_err(HealthError::Io)?;
    stream
        .set_read_timeout(Some(timeout))
        .map_err(HealthError::Io)?;
    stream
        .set_write_timeout(Some(timeout))
        .map_err(HealthError::Io)?;
    stream
        .write_all(b"GET / HTTP/1.0\r\n\r\n")
        .map_err(HealthError::Io)?;
    let mut response = String::new();
    stream
        .read_to_string(&mut response)
        .map_err(HealthError::Io)?;
    let tick = response
        .strip_prefix("HTTP/1.1 200 OK")
        .and_then(|rest| rest.split("ok tick=").nth(1))
        .and_then(|rest| rest.trim().parse().ok());
    tick.ok_or(HealthError::BadResponse(response))
}
