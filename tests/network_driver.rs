use std::{
    io::{Read, Write},
    sync::atomic::AtomicBool,
};
use vibe_irix::network::{Driver, Request, Status};
fn server(reply: String) -> (String, std::thread::JoinHandle<String>) {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let worker = std::thread::spawn(move || {
        let (mut socket, _) = listener.accept().unwrap();
        socket
            .set_read_timeout(Some(std::time::Duration::from_secs(5)))
            .unwrap();
        let mut bytes = Vec::new();
        let mut buffer = [0; 4096];
        loop {
            let count = socket.read(&mut buffer).unwrap();
            assert!(count > 0);
            bytes.extend_from_slice(&buffer[..count]);
            if let Some(end) = bytes.windows(4).position(|b| b == b"\r\n\r\n") {
                let head = String::from_utf8_lossy(&bytes[..end]);
                let length = head
                    .lines()
                    .find_map(|l| {
                        l.to_ascii_lowercase()
                            .strip_prefix("content-length:")
                            .and_then(|v| v.trim().parse::<usize>().ok())
                    })
                    .unwrap_or(0);
                if bytes.len() >= end + 4 + length {
                    break;
                }
            }
        }
        socket.write_all(reply.as_bytes()).unwrap();
        String::from_utf8(bytes).unwrap()
    });
    (url, worker)
}
#[test]
fn gateway_records_payload_status_and_source_without_query_or_headers() {
    let driver = Driver::default();
    let (url, server) =
        server("HTTP/1.1 201 Created\r\nContent-Length: 2\r\nConnection: close\r\n\r\nOK".into());
    let response = driver
        .request(
            Request {
                url: format!("{url}/submit?token=private"),
                method: "POST".into(),
                headers: std::collections::BTreeMap::from([(
                    "Authorization".into(),
                    "Bearer secret".into(),
                )]),
                body: b"hello".to_vec(),
                ..Default::default()
            },
            "Test client",
        )
        .wait(&AtomicBool::new(false))
        .unwrap();
    assert_eq!(response.status, 201);
    assert!(server.join().unwrap().ends_with("hello"));
    let snapshot = driver.snapshot();
    assert_eq!(snapshot.sent, 5);
    assert_eq!(snapshot.received, 2);
    let row = &snapshot.records[0];
    assert_eq!(row.status, Status::Complete);
    assert_eq!(row.source, "Test client");
    assert!(!row.destination.contains("private"));
    assert!(!row.destination.contains('?'));
}
#[test]
fn offline_scheme_and_redirect_policies_are_enforced_before_egress() {
    let driver = Driver::default();
    driver.set_online(false);
    assert!(
        driver
            .request(
                Request {
                    url: "http://blocked.test/".into(),
                    ..Default::default()
                },
                "Offline test"
            )
            .wait(&AtomicBool::new(false))
            .is_err()
    );
    assert_eq!(driver.snapshot().records[0].status, Status::Denied);
    driver.set_online(true);
    driver.block("blocked.test", true).unwrap();
    let (url,server)=server("HTTP/1.1 302 Found\r\nLocation: http://sub.blocked.test/private\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".into());
    let error = driver
        .request(
            Request {
                url,
                ..Default::default()
            },
            "Redirect test",
        )
        .wait(&AtomicBool::new(false))
        .unwrap_err();
    assert!(error.contains("Host blocked"));
    server.join().unwrap();
    let snapshot = driver.snapshot();
    assert_eq!(snapshot.records.last().unwrap().hops.len(), 1);
    assert_eq!(snapshot.records.last().unwrap().status, Status::Denied);
    assert!(
        driver
            .request(
                Request {
                    url: "file:///etc/passwd".into(),
                    ..Default::default()
                },
                "Scheme test"
            )
            .wait(&AtomicBool::new(false))
            .is_err()
    );
}
#[test]
fn body_limits_are_enforced_and_received_bytes_are_accounted() {
    let driver = Driver::default();
    let (url, server) = server(
        "HTTP/1.1 200 OK\r\nContent-Length: 10\r\nConnection: close\r\n\r\n0123456789".into(),
    );
    assert!(
        driver
            .request(
                Request {
                    url,
                    limit: 4,
                    ..Default::default()
                },
                "Limit test"
            )
            .wait(&AtomicBool::new(false))
            .is_err()
    );
    server.join().unwrap();
    assert_eq!(driver.snapshot().records[0].status, Status::Failed);
    assert_eq!(driver.snapshot().received, 10);
}
