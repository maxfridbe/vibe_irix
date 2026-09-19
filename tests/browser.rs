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

#[test]
fn css_layout_stylesheet_and_narrow_screenshots() {
    use base64::Engine;
    use std::io::{Read, Write};
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    let logo = base64::engine::general_purpose::STANDARD.encode(include_bytes!(
        "../assets/android-res/mipmap-mdpi/ic_launcher.png"
    ));
    let html = include_str!("fixtures/navigator/retro-layout.html")
        .replace("LOGO_DATA", &format!("data:image/png;base64,{logo}"));
    let server = std::thread::spawn(move || {
        for _ in 0..3 {
            let (mut stream, _) = listener.accept().unwrap();
            stream
                .set_read_timeout(Some(std::time::Duration::from_secs(5)))
                .unwrap();
            let mut data = [0; 4096];
            let n = stream.read(&mut data).unwrap();
            let request = String::from_utf8_lossy(&data[..n]);
            let path = request.split_whitespace().nth(1).unwrap();
            let (kind, body) = match path {
                "/site.css" => (
                    "text/css",
                    include_str!("fixtures/navigator/retro-layout.css").to_owned(),
                ),
                "/styled" => (
                    "text/html",
                    html.replace("STYLESHEET", "<link rel='stylesheet' href='/site.css'>"),
                ),
                _ => ("text/html", html.replace("STYLESHEET", "")),
            };
            write!(stream,"HTTP/1.1 200 OK\r\nContent-Type: {kind}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",body.len()).unwrap();
        }
    });
    let mut h = Harness::default();
    h.shell.desktop.windows.clear();
    let id = h.shell.desktop.launch(AppKind::Browser);
    h.shell.desktop.window(id).pos = [240., 20.];
    h.shell.desktop.window(id).size = [1010., 745.];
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
    h.frame(vec![Event::Text(base)]);
    h.key(Key::Enter, Modifiers::NONE);
    wait_for(&mut h, "The Workstation Journal");
    std::fs::create_dir_all("screenshots").unwrap();
    h.capture("screenshots/navigator-classic-gray.png");
    h.click_text("Apply page stylesheet");
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    while !vibe_irix::network::driver()
        .snapshot()
        .records
        .iter()
        .any(|r| r.source == "Markdown Navigator / stylesheet")
    {
        assert!(std::time::Instant::now() < deadline);
        std::thread::sleep(std::time::Duration::from_millis(10));
        h.frame(vec![]);
    }
    server.join().unwrap();
    for _ in 0..30 {
        std::thread::sleep(std::time::Duration::from_millis(10));
        h.frame(vec![]);
    }
    assert!(h.output.shapes.iter().any(|s| matches!(&s.shape, bevy_egui::egui::Shape::Rect(r) if r.fill == bevy_egui::egui::Color32::from_rgb(233,226,204))), "external stylesheet supplies the page background");
    assert!(
        h.text_position("At the workbench").unwrap().x
            > h.text_position("Explore").unwrap().x + 100.
    );
    h.capture("screenshots/navigator-css-tables-wide.png");
    h.shell.desktop.window(id).size = [430., 730.];
    h.shell.desktop.window(id).commit_geometry();
    h.settle();
    assert!(
        h.text_position("At the workbench").unwrap().y
            > h.text_position("Explore").unwrap().y + 80.
    );
    h.capture("screenshots/navigator-css-tables-narrow.png");
    assert!(h.text_position("The Workstation Journal").is_some());
}
