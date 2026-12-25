//! Minimal zero-dependency reachability check for a running Serein Bridge instance.
//!
//! Compile and run:
//! ```sh
//! rustc tools/check_bridge.rs -o check_bridge
//! ./check_bridge              # checks 127.0.0.1:6767
//! ./check_bridge 192.168.1.10:6767
//! ```

use std::env;
use std::net::{TcpStream, ToSocketAddrs};
use std::process::ExitCode;
use std::time::{Duration, Instant};

const DEFAULT_ADDR: &str = "127.0.0.1:6767";
const TIMEOUT: Duration = Duration::from_secs(3);

fn main() -> ExitCode {
    let target = env::args().nth(1).unwrap_or_else(|| DEFAULT_ADDR.to_string());

    let mut addrs = match target.to_socket_addrs() {
        Ok(iter) => iter,
        Err(err) => {
            eprintln!("Invalid address '{target}': {err}");
            return ExitCode::from(2);
        }
    };

    let Some(addr) = addrs.next() else {
        eprintln!("Could not resolve '{target}'.");
        return ExitCode::from(2);
    };

    let start = Instant::now();
    match TcpStream::connect_timeout(&addr, TIMEOUT) {
        Ok(_) => {
            let ms = start.elapsed().as_millis();
            println!("Serein Bridge is reachable at {addr} ({ms} ms).");
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("Serein Bridge is not reachable at {addr}: {err}");
            ExitCode::from(1)
        }
    }
}
