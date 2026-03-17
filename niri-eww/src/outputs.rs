mod ipc;
use niri_ipc::{Request, Response, socket::Socket};

fn main() {
    let mut socket = Socket::connect().expect("could not connect to niri socket");
    let reply = socket
        .send(Request::Outputs)
        .expect("failed to send Outputs request");

    match reply {
        Ok(Response::Outputs(outputs)) => {
            let names: Vec<String> = outputs.into_keys().collect();
            println!("{}", serde_json::to_string(&names).unwrap());
        }
        Ok(other) => panic!("unexpected response: {other:?}"),
        Err(e) => panic!("niri error: {e}"),
    }
}
