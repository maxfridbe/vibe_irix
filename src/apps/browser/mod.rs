mod backend;
mod chrome;
mod document;
mod html_tables;
use crate::image_resources as images;
mod splash;
mod state;
mod tables;
mod toolbar;
use super::*;
use state::Browser;
use std::sync::{Arc, Mutex};

pub(super) fn show(ui: &mut Ui, w: &mut ShellWindow) {
    let key = Id::new(("netscape", w.id));
    let state = ui.data_mut(|data| {
        data.get_temp_mut_or_default::<Arc<Mutex<Browser>>>(key)
            .clone()
    });
    let Ok(mut browser) = state.lock() else {
        ui.label("Navigator state unavailable");
        return;
    };
    browser.poll();
    let now = ui.input(|i| i.time);
    let started = *browser.started.get_or_insert(now);
    let loading = browser.pending.is_some();
    if loading {
        ui.ctx()
            .request_repaint_after(std::time::Duration::from_millis(50));
    }
    ui.spacing_mut().item_spacing.y = 1.;
    chrome::show(ui, key, &mut browser);
    ui.set_max_width((ui.clip_rect().right() - ui.min_rect().left()).max(1.));
    let status_height = status_height(ui) + ui.spacing().item_spacing.y;
    let height = (ui.available_height() - status_height).max(35.);
    let revision = browser.revision;
    browser.images.reset(revision);
    let splash_visible = !browser.splash_dismissed && now - started < 1.4;
    if splash_visible {
        if splash::show(ui, height, (now - started) as f32 / 1.4) {
            browser.splash_dismissed = true;
        }
        ui.ctx()
            .request_repaint_after(std::time::Duration::from_millis(30));
    } else {
        let background = if browser.source {
            retro_page::DEFAULT_BACKGROUND
        } else {
            browser.page.appearance.background
        };
        let clicked = crate::scroll::vertical_pane(
            ui,
            key.with(browser.revision),
            height,
            Color32::from_rgb(background[0], background[1], background[2]),
            |ui| {
                if browser.source {
                    ui.add(
                        Label::new(
                            RichText::new(&browser.page.markdown)
                                .monospace()
                                .color(Color32::BLACK),
                        )
                        .wrap(),
                    );
                    None
                } else {
                    if browser.page.url == "about:home" {
                        splash::welcome(ui);
                    }
                    let Browser {
                        page, zoom, images, ..
                    } = &mut *browser;
                    page.show(ui, *zoom, images)
                }
            },
        );
        if let Some(link) = clicked {
            let base = browser.page.url.clone();
            browser.visit(&link, Some(&base));
        }
    }
    chrome::status(ui, &mut browser);
}

pub(super) fn release(ctx: &Context, id: u64) {
    let key = Id::new(("netscape", id));
    if let Some(state) = ctx.data(|data| data.get_temp::<Arc<Mutex<Browser>>>(key))
        && let Ok(mut browser) = state.lock()
    {
        browser.stop();
    }
    ctx.data_mut(|data| data.remove::<Arc<Mutex<Browser>>>(key));
}

#[cfg(test)]
mod tests {
    use super::*;
    use document::Document;
    use std::sync::mpsc;
    #[test]
    fn converts_html_and_rejects_active_links() {
        let page = backend::convert("https://example.com/docs/index.html".into(), "<h1>Hello</h1><script>bad()</script><style>bad css</style><p>Read <a href='../next'>next</a>.</p>").unwrap();
        assert!(page.markdown.contains("# Hello"));
        assert!(page.markdown.contains("[next](../next)"));
        assert!(!page.markdown.contains("bad"));
        assert_eq!(
            backend::address("../next", Some(&page.url)).unwrap(),
            "https://example.com/next"
        );
        assert!(backend::address("javascript:alert(1)", Some(&page.url)).is_err());
        assert!(backend::address("file:///etc/passwd", None).is_err());
    }
    #[test]
    fn history_discards_forward_branch_and_stopped_results() {
        let mut browser = Browser::default();
        browser.accept(Document::new("https://one.test".into(), "one".into()));
        browser.accept(Document::new("https://two.test".into(), "two".into()));
        browser.travel(-1);
        browser.accept(Document::new("https://three.test".into(), "three".into()));
        assert_eq!(browser.history.len(), 3);
        assert_eq!(browser.page.url, "https://three.test");
        let (sender, receiver) = mpsc::channel();
        browser.pending = Some(receiver);
        browser.stopped = true;
        sender.send(Ok(document::home())).unwrap();
        browser.poll();
        assert_eq!(browser.page.url, "https://three.test");
    }
}
