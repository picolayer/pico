//! End to end, headless: the real panel in a real (test) window, driven by keyboard input as you
//! would, against a real hub running in this process. Each test is a story from docs/stories.md.

#![allow(clippy::unwrap_used, reason = "tests and benchmarks should fail loudly")]

use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{AppContext as _, Entity, TestAppContext, WindowHandle, base::Root, px, size};
use pico_app::backend::Backend;
use pico_app::spotlight::{Dismissed, FromHub, Spotlight};
use pico_hub::Hub;
use pico_protocol::{Patch, Request};
use std::cell::Cell;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::broadcast;

/// The hub, in this process, behind the same interface the app uses for the real one.
struct InProcess(Arc<Hub>);

impl Backend for InProcess {
    fn say(&self, text: &str) -> anyhow::Result<Request> {
        Ok(self.0.say(text)?)
    }
}

struct Panel {
    window: WindowHandle<Root>,
    view: Entity<Spotlight>,
    hub: Arc<Hub>,
    hidden: Rc<Cell<bool>>,
    /// The hub's changes, fed to the panel on the test's own thread (the scheduler is
    /// deterministic; the app uses a thread of its own for this).
    changes: std::cell::RefCell<broadcast::Receiver<Patch>>,
}

fn open(cx: &mut TestAppContext) -> Panel {
    cx.update(gpui_kit::init);
    let hub = Arc::new(Hub::in_memory().unwrap());
    hub.say("an earlier request").unwrap();
    let hidden = Rc::new(Cell::new(false));
    let backend = Arc::new(InProcess(Arc::clone(&hub)));
    let mut view = None;
    let flag = Rc::clone(&hidden);
    let window = cx.open_window(size(px(680.), px(440.)), |window, cx| {
        let v = cx.new(|cx| Spotlight::new(backend, window, cx));
        cx.subscribe(&v, move |_, _, _: &Dismissed, _| flag.set(true)).detach();
        view = Some(v.clone());
        Root::new(v, window, cx)
    });
    let view = view.unwrap();
    let changes = std::cell::RefCell::new(hub.subscribe());
    let _ = view.read_with(cx, |v, _| v.feed()).unbounded_send(FromHub::Loaded(hub.view()));
    let panel = Panel { window, view, hub, hidden, changes };
    wait_until(cx, &panel, |shown| shown == [row("an earlier request", "now")]);
    panel
}

fn row(text: &str, status: &str) -> (String, String) {
    (text.into(), status.into())
}

/// Run the app until `ok` holds for what the panel shows, feeding it the hub's changes.
fn wait_until(cx: &mut TestAppContext, panel: &Panel, ok: impl Fn(Vec<(String, String)>) -> bool) {
    for _ in 0..300 {
        cx.run_until_parked();
        let feed = panel.view.read_with(cx, |v, _| v.feed());
        while let Ok(p) = panel.changes.borrow_mut().try_recv() {
            let _ = feed.unbounded_send(FromHub::Patch(p));
        }
        cx.run_until_parked();
        if ok(cx.read(|cx| panel.view.read(cx).shown())) {
            return;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    panic!("the panel never showed it: {:?}", cx.read(|cx| panel.view.read(cx).shown()));
}

#[gpui_kit::test]
fn what_you_type_and_send_shows_at_once_then_is_kept(cx: &mut TestAppContext) {
    let panel = open(cx);
    cx.update_window(panel.window.into(), |_, window, cx| {
        window.render_frame(cx);
        window.click("prompt", cx);
        window.input("fix the flaky test", cx);
        window.press("enter", cx);
    })
    .unwrap();
    assert_eq!(
        cx.read(|cx| panel.view.read(cx).shown())[0],
        row("fix the flaky test", "now"),
        "it shows as sent at once: no \"sending\" flashing before the hub confirms it"
    );
    cx.run_until_parked();
    cx.update_window(panel.window.into(), |_, window, cx| {
        window.render_frame(cx);
        assert_eq!(window.find("prompt").value(), Some(""), "the prompt is ready for the next");
    })
    .unwrap();
    wait_until(cx, &panel, |shown| shown == [row("fix the flaky test", "now"), row("an earlier request", "now")]);
    assert_eq!(&*panel.hub.view().requests[0].text, "fix the flaky test", "the hub kept it");
}

#[gpui_kit::test]
fn what_someone_else_says_shows_up_live(cx: &mut TestAppContext) {
    let panel = open(cx);
    panel.hub.say("said from the phone").unwrap();
    wait_until(cx, &panel, |shown| shown.first().is_some_and(|(t, _)| t == "said from the phone"));
}

#[gpui_kit::test]
fn esc_clears_what_you_typed_then_puts_the_panel_away(cx: &mut TestAppContext) {
    let panel = open(cx);
    cx.update_window(panel.window.into(), |_, window, cx| {
        window.render_frame(cx);
        window.click("prompt", cx);
        window.input("half a thought", cx);
        window.press("escape", cx);
        assert_eq!(window.find("prompt").value(), Some(""));
    })
    .unwrap();
    assert!(!panel.hidden.get(), "the first Esc only clears");
    cx.update_window(panel.window.into(), |_, window, cx| window.press("escape", cx)).unwrap();
    cx.run_until_parked();
    assert!(panel.hidden.get(), "the second puts it away");
}

#[gpui_kit::test]
fn blank_sends_nothing(cx: &mut TestAppContext) {
    let panel = open(cx);
    cx.update_window(panel.window.into(), |_, window, cx| {
        window.render_frame(cx);
        window.click("prompt", cx);
        window.input("   ", cx);
        window.press("enter", cx);
    })
    .unwrap();
    cx.run_until_parked();
    assert_eq!(cx.read(|cx| panel.view.read(cx).shown()), [row("an earlier request", "now")]);
    assert_eq!(panel.hub.view().requests.len(), 1);
}

#[gpui_kit::test]
fn the_prompt_and_its_caret_grow_with_the_text_size(cx: &mut TestAppContext) {
    let panel = open(cx);
    let height = |cx: &mut TestAppContext| {
        cx.update_window(panel.window.into(), |_, window, cx| {
            window.render_frame(cx);
            window.find("prompt").bounds().size.height
        })
        .unwrap()
    };
    let normal = height(cx);
    cx.update(|cx| {
        let big = pico_app::config::AppearanceConfig { font_size: 24., ..Default::default() };
        let (look, _) = pico_app::theme::Look::new(&big, &pico_app::theme::Themes::default(), false, |_| true);
        cx.set_global(look);
        cx.refresh_windows();
    });
    cx.run_until_parked();
    let big = height(cx);
    // The field's line, and the caret drawn at 85% of it, follow the text: the prompt's text is 1.2
    // times the size, and its line FIELD_LINE times that; the padding around it stays.
    let grown = f32::from(big - normal);
    let line_grows = (24. - 13.5) * 1.2 * pico_app::ui::FIELD_LINE;
    assert!(grown > line_grows * 0.9, "the prompt is {big:?} at 24 points and {normal:?} at 13.5");
}
