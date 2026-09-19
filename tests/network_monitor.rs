mod support;
use std::io::{Read, Write};
use support::Harness;
use vibe_irix::{
    model::AppKind,
    network::{Request, driver},
};
#[test]
fn monitor_displays_real_request_telemetry() {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}/reference-page", listener.local_addr().unwrap());
    let worker = std::thread::spawn(move || {
        let (mut socket, _) = listener.accept().unwrap();
        let mut buffer = [0; 4096];
        assert!(socket.read(&mut buffer).unwrap() > 0);
        socket
            .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 5\r\nConnection: close\r\n\r\nHello")
            .unwrap();
    });
    driver()
        .request(
            Request {
                url,
                ..Default::default()
            },
            "Local HTTP fixture",
        )
        .wait(&std::sync::atomic::AtomicBool::new(false))
        .unwrap();
    worker.join().unwrap();
    let mut h = Harness::default();
    h.shell.desktop.windows.clear();
    h.shell.desktop.launch(AppKind::Network);
    h.settle();
    assert!(h.text_position("Interface: vnet0").is_some());
    assert!(h.text_position("Complete").is_some());
    h.capture("screenshots/network-monitor.png");
}
