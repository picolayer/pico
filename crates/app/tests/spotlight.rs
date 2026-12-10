//! End to end, headless: the real panel in a real (test) window, driven by keyboard input as you
//! would, against a real hub running in this process. Each test is a story from docs/stories.md.

use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{AppContext as _, Entity, TestAppContext, WindowHandle, base::Root, px, size};
use pico_app::backend::Backend;
use pico_app::spotlight::{FromHub, Spotlight};
use pico_hub::Hub;
use pico_protocol::{Patch, Request, View};
use std::cell::Cell;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::broadcast::{self, error::RecvError};

/// The hub, in this process, behind the same interface the app uses for the real one.
#[allow(dead_code)]
struct InProcess(Arc<Hub>);

impl Backend for InProcess {
    fn view(&self) -> anyhow::Result<View> {
        Ok(self.0.view())
    }
    fn say(&self, text: &str) -> anyhow::Result<Request> {
        Ok(self.0.say(text)?)
    }
    fn stream(&self, cursor: u64, on_patch: &mut dyn FnMut(Patch) -> bool) -> anyhow::Result<()> {
        let mut rx = self.0.subscribe();
        let mut last = cursor;
        for p in self.0.since(cursor)? {
            last = p.cursor;
            if !on_patch(p) {
                return Ok(());
            }
        }
        loop {
            match rx.blocking_recv() {
                Ok(p) if p.cursor > last => {
                    last = p.cursor;
                    if !on_patch(p) {
                        return Ok(());
                    }
                }
                Ok(_) | Err(RecvError::Lagged(_)) => {}
                Err(RecvError::Closed) => return Ok(()),
            }
        }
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
    let backend = Arc::new(InProcess(hub.clone()));
    let mut view = None;
    let flag = hidden.clone();
    let window = cx.open_window(size(px(680.), px(440.)), |window, cx| {
        let v = cx.new(|cx| Spotlight::new(backend, window, cx));
        v.update(cx, |v, _| v.on_hide(move |_, _| flag.set(true)));
        view = Some(v.clone());
        Root::new(v, window, cx)
    });
    let view = view.unwrap();
    let changes = std::cell::RefCell::new(hub.subscribe());
    let _ = view.read_with(cx, |v, _| v.feed()).unbounded_send(FromHub::Loaded(hub.view()));
    let panel = Panel { window, view, hub, hidden, changes };
    wait_until(cx, &panel, |shown| shown == [("an earlier request".into(), false)]);
    panel
}

/// Run the app until `ok` holds for what the panel shows (the stream is on its own thread).
fn wait_until(cx: &mut TestAppContext, panel: &Panel, ok: impl Fn(Vec<(String, bool)>) -> bool) {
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
    cx.run_until_parked();
    cx.update_window(panel.window.into(), |_, window, cx| {
        window.render_frame(cx);
        assert_eq!(window.find("prompt").value(), Some(""), "the prompt is ready for the next");
    })
    .unwrap();
    wait_until(cx, &panel, |shown| {
        shown == [("fix the flaky test".into(), false), ("an earlier request".into(), false)]
    });
    assert_eq!(panel.hub.view().requests[0].text, "fix the flaky test", "the hub kept it");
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
    assert_eq!(cx.read(|cx| panel.view.read(cx).shown()), [("an earlier request".to_string(), false)]);
    assert_eq!(panel.hub.view().requests.len(), 1);
}
