use std::net::TcpListener;
use tungstenite::accept;

pub fn start_ws_server() {
    std::thread::spawn(|| {
        let server = TcpListener::bind("127.0.0.1:42069").unwrap();

        for stream in server.incoming() {
            let mut ws = accept(stream.unwrap()).unwrap();

            loop {
                let msg = ws.read().unwrap();
                if msg.to_text().unwrap() == "heartbeat" {
                    let _ = ws.write("alive".into());
                }
            }
        }
    });
}
