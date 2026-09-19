#[path = "../tests/support/mod.rs"]
mod support;
use bevy_egui::egui::{Event, Id, Key, Modifiers};
use vibe_irix::model::AppKind;
fn main() {
    use std::io::{Read, Write};
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}/welcome", listener.local_addr().unwrap());
    let server = std::thread::spawn(move || {
        let html=b"<h1>Images in Markdown Navigator</h1><p>Images now load alongside the page text. This linked logo uses a relative image URL.</p><p><a href='/next'><img src='/logo.png' alt='Vibe IRIX logo'></a></p><p>Resize the window or change the page zoom: the image keeps its proportions and fits the available width.</p>";
        let png = include_bytes!("../assets/android-res/mipmap-xxxhdpi/ic_launcher.png");
        for (kind, body) in [
            ("text/html", html.as_slice()),
            ("image/png", png.as_slice()),
        ] {
            let (mut socket, _) = listener.accept().unwrap();
            let mut request = [0; 4096];
            assert!(socket.read(&mut request).unwrap() > 0);
            write!(socket,"HTTP/1.1 200 OK\r\nContent-Type: {kind}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",body.len()).unwrap();
            socket.write_all(body).unwrap();
        }
    });
    let mut h = support::Harness::default();
    h.shell.desktop.windows.clear();
    let id = h.shell.desktop.launch(AppKind::Browser);
    h.shell.desktop.window(id).pos = [250., 45.];
    h.shell.desktop.window(id).size = [850., 675.];
    h.settle();
    h.ctx
        .memory_mut(|m| m.request_focus(Id::new(("netscape", id)).with("location")));
    h.key(
        Key::A,
        Modifiers {
            ctrl: true,
            command: true,
            ..Modifiers::NONE
        },
    );
    h.frame(vec![Event::Text(url)]);
    h.key(Key::Enter, Modifiers::NONE);
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
    while !server.is_finished() || h.text_position("Images in Markdown Navigator").is_none() {
        assert!(
            std::time::Instant::now() < deadline,
            "Image page did not load"
        );
        std::thread::sleep(std::time::Duration::from_millis(20));
        h.frame(vec![]);
    }
    server.join().unwrap();
    for _ in 0..30 {
        std::thread::sleep(std::time::Duration::from_millis(20));
        h.frame(vec![]);
    }
    h.capture("screenshots/markdown-navigator-images.png");
}
