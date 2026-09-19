//! Opt-in real-network visual review; never part of the deterministic test suite.
mod support;
use bevy_egui::egui::{Event, Id, Key, Modifiers, Shape};
use support::Harness;
use vibe_irix::model::AppKind;

fn texts(shape: &Shape, out: &mut Vec<String>) {
    match shape {
        Shape::Text(text) => out.push(text.galley.text().into()),
        Shape::Vec(shapes) => {
            for shape in shapes {
                texts(shape, out);
            }
        }
        _ => {}
    }
}
fn visible_text(h: &Harness) -> Vec<String> {
    let mut result = Vec::new();
    for shape in &h.output.shapes {
        texts(&shape.shape, &mut result);
    }
    result
}

#[test]
#[ignore = "Fetches live websites and writes visual review artifacts; run explicitly"]
fn review_real_sites() {
    let directory = "Artifacts/screenshots/live-sites";
    std::fs::create_dir_all(directory).unwrap();
    let sites = if std::env::var_os("VIBE_REVIEW_SPACEJAM").is_some() {
        vec![
            ("spacejam", "https://www.spacejam.com/"),
            ("spacejam-1996", "https://www.spacejam.com/1996/"),
        ]
    } else {
        vec![
            ("hackernews", "https://news.ycombinator.com/"),
            ("reddit", "https://www.reddit.com/"),
            ("old-reddit", "https://old.reddit.com/"),
        ]
    };
    for (name, url) in sites {
        let mut h = Harness::default();
        h.shell.desktop.windows.clear();
        let id = h.shell.desktop.launch(AppKind::Browser);
        h.shell.desktop.window(id).pos = [230., 15.];
        h.shell.desktop.window(id).size = [1030., 730.];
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
        h.frame(vec![Event::Text(url.into())]);
        h.key(Key::Enter, Modifiers::NONE);
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(75);
        while std::time::Instant::now() < deadline {
            std::thread::sleep(std::time::Duration::from_millis(50));
            h.frame(vec![]);
            if !visible_text(&h).iter().any(|s| s.starts_with("Loading ")) {
                break;
            }
        }
        for _ in 0..10 {
            std::thread::sleep(std::time::Duration::from_millis(20));
            h.frame(vec![]);
        }
        let images_deadline = std::time::Instant::now() + std::time::Duration::from_secs(15);
        while std::time::Instant::now() < images_deadline
            && (vibe_irix::network::driver().snapshot().active > 0
                || visible_text(&h).iter().any(|s| s.contains("Loading image")))
        {
            std::thread::sleep(std::time::Duration::from_millis(50));
            h.frame(vec![]);
        }
        h.capture(&format!("{directory}/{name}-wide.png"));
        let text = visible_text(&h).join("\n");
        std::fs::write(format!("{directory}/{name}-text.txt"), &text).unwrap();
        println!(
            "{name}: {}",
            text.lines()
                .find(|s| s.starts_with("Document:")
                    || s.starts_with("HTTP ")
                    || s.starts_with("Loading ")
                    || s.contains("error"))
                .unwrap_or("inspect capture")
        );
        h.shell.desktop.window(id).size = [440., 730.];
        h.shell.desktop.window(id).commit_geometry();
        h.capture(&format!("{directory}/{name}-narrow.png"));
    }
    let records = vibe_irix::network::driver().snapshot().records;
    let summary = records
        .iter()
        .map(|r| {
            format!(
                "{} | {} | {:?} | {:?} | {} bytes | {}",
                r.source, r.destination, r.status, r.code, r.received, r.error
            )
        })
        .collect::<Vec<_>>()
        .join("\n");
    std::fs::write(format!("{directory}/network.txt"), &summary).unwrap();
    println!("{summary}");
}

#[test]
#[ignore = "Saves live public response bodies for local diagnosis only"]
fn save_real_responses() {
    let directory = "Artifacts/screenshots/live-sites";
    std::fs::create_dir_all(directory).unwrap();
    let sites = if std::env::var_os("VIBE_REVIEW_SPACEJAM").is_some() {
        vec![
            ("spacejam", "https://www.spacejam.com/"),
            ("spacejam-1996", "https://www.spacejam.com/1996/"),
        ]
    } else {
        vec![
            ("hackernews", "https://news.ycombinator.com/"),
            ("reddit", "https://www.reddit.com/"),
            ("old-reddit", "https://old.reddit.com/"),
        ]
    };
    for (name, url) in sites {
        let result = vibe_irix::network::driver()
            .request(
                vibe_irix::network::Request {
                    url: url.into(),
                    limit: 2 * 1024 * 1024,
                    headers: std::collections::BTreeMap::from([
                        ("User-Agent".into(), "VibeIRIX-Navigator/1.0".into()),
                        (
                            "Accept".into(),
                            "text/html, text/markdown, text/plain;q=0.8".into(),
                        ),
                    ]),
                    ..Default::default()
                },
                "Navigator live response diagnosis",
            )
            .wait(&std::sync::atomic::AtomicBool::new(false))
            .unwrap();
        println!("{name}: HTTP {} final {}", result.status, result.url);
        std::fs::write(format!("{directory}/{name}.html"), result.text()).unwrap();
    }
}
