mod support;
use bevy_egui::egui::{Event, Id, Key, Modifiers};
use support::Harness;
use vibe_irix::model::AppKind;

#[test]
fn navigator_location_links_history_and_resize() {
    use std::io::{Read, Write};
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let server = std::thread::spawn(move || {
        for html in [
            "<h1>First page</h1><a href='/second'>Continue reading</a>",
            "<h1>Second page</h1><p>Linked page loaded.</p>",
        ] {
            let (mut stream, _) = listener.accept().unwrap();
            let mut request = [0; 4096];
            assert!(stream.read(&mut request).unwrap() > 0);
            write!(stream, "HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{html}", html.len()).unwrap();
        }
    });
    let mut h = Harness::default();
    h.shell.desktop.windows.clear();
    let id = h.shell.desktop.launch(AppKind::Browser);
    h.shell.desktop.window(id).pos = [240., 30.];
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
    wait_for(&mut h, "First page");
    h.click_text("Continue reading");
    wait_for(&mut h, "Second page");
    h.click_text("Back");
    wait_for(&mut h, "First page");
    h.shell.desktop.window(id).size = [420., 540.];
    h.settle();
    assert!(h.text_position("Continue reading").is_some());
    server.join().unwrap();
}
fn wait_for(h: &mut Harness, text: &str) {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    while h.text_position(text).is_none() {
        if std::time::Instant::now() >= deadline {
            h.capture("/tmp/navigator-failure.png");
            panic!("Missing {text}");
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
        h.frame(vec![]);
    }
}

#[test]
fn navigator_splash_dismisses_and_welcome_survives_narrow_resize() {
    let mut h = Harness::default();
    h.shell.desktop.windows.clear();
    let id = h.shell.desktop.launch(AppKind::Browser);
    h.shell.desktop.window(id).pos = [230., 30.];
    h.settle();
    assert_eq!(AppKind::Browser.title(), "Markdown Navigator");
    assert!(h.text_position("Click or tap to continue").is_some());
    h.click_text("Click or tap to continue");
    h.settle();
    assert!(h.text_position("Click or tap to continue").is_none());
    h.shell.desktop.window(id).size = [420., 640.];
    h.settle();
    assert!(h.text_position("Location:").is_some());
    assert!(h.text_position("Markdown Navigator").is_some());
    h.time += 2.;
    h.settle();
    assert!(h.text_position("Click or tap to continue").is_none());
}
