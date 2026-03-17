mod ipc;

use ipc::{IconCache, State};
use niri_ipc::{Request, socket::Socket};
use std::io::Write;

fn main() {
    let icons = IconCache::new();
    let mut socket = Socket::connect().expect("could not connect to niri socket");

    match socket
        .send(Request::EventStream)
        .expect("failed to send EventStream request")
    {
        Ok(niri_ipc::Response::Handled) => {}
        other => panic!("unexpected reply to EventStream: {other:?}"),
    }

    let mut next_event = socket.read_events();
    let mut state = State::default();

    loop {
        match next_event() {
            Ok(event) => {
                if state.apply(event) {
                    println!(
                        "{}",
                        serde_json::to_string(&state.to_output_map(&icons)).unwrap()
                    );
                    let _ = std::io::stdout().flush();
                }
            }
            Err(e) => {
                eprintln!("niri IPC error: {e}");
                std::process::exit(1);
            }
        }
    }
}
