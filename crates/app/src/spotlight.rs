//! The spotlight panel: the prompt, and what you've told Pico, newest first. It draws its own copy
//! of the hub's view, kept current by the live stream; what you send shows at once, and is
//! confirmed when the hub's change arrives.

use crate::backend::Backend;
use crate::config::Element;
use crate::theme::{self, Look, space};
use crate::time::ago;
use crate::ui;
use futures::StreamExt as _;
use futures::channel::mpsc;
use gpui_kit::component::Sizable as _;
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::{
    AnyElement, App, AppContext as _, BoxShadow, Context, Entity, EventEmitter, FocusHandle, Focusable,
    InteractiveElement as _, IntoElement, KeyDownEvent, MouseButton, ParentElement as _, Render, SharedString,
    StatefulInteractiveElement as _, Styled as _, Subscription, Window, div, hsla, point, prelude::FluentBuilder as _,
    px, relative,
};
use pico_protocol::{Patch, View, now_ms};
use std::sync::Arc;
use std::time::Duration;

/// What reaches the panel from the hub.
pub enum FromHub {
    Loaded(View),
    Patch(Patch),
    /// The hub can't be reached; it's being tried again.
    Away(String),
    /// What you sent was taken (its key) or wasn't (why).
    Sent {
        pending: u64,
        result: Result<String, String>,
    },
}

/// You put the panel away: Esc with nothing typed, or a click elsewhere.
pub struct Dismissed;

/// Something you sent that the hub hasn't confirmed yet.
#[derive(Clone, Debug)]
struct Pending {
    id: u64,
    text: SharedString,
    /// When you sent it: it looks sent at once, and says "sending" only if the hub is slow.
    at: i64,
    /// The hub's key for it, once it answered: it goes when the change with that key arrives.
    key: Option<String>,
    failed: Option<String>,
}

pub struct Spotlight {
    backend: Arc<dyn Backend>,
    input: Entity<InputState>,
    view: View,
    pending: Vec<Pending>,
    next_pending: u64,
    /// The row picked with ↑ and ↓, counting pending ones first.
    selected: Option<usize>,
    /// Why the hub can't be reached, while it can't.
    away: Option<String>,
    /// Something to say about Pico itself, such as a mistake in `config.toml`.
    notice: Option<SharedString>,
    loaded: bool,
    /// For measuring (script/compare): when each request from the hub was said, until its row
    /// has been drawn.
    traced: Vec<i64>,
    focus: FocusHandle,
    to_self: mpsc::UnboundedSender<FromHub>,
    _subscriptions: Vec<Subscription>,
}

impl EventEmitter<Dismissed> for Spotlight {}

impl Spotlight {
    pub fn new(backend: Arc<dyn Backend>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let input = cx.new(|cx| InputState::new(window, cx).placeholder("Tell Pico…"));
        let subscriptions = vec![
            cx.subscribe_in(&input, window, |this: &mut Self, _, ev: &InputEvent, window, cx| {
                if let InputEvent::PressEnter { .. } = ev {
                    this.send(window, cx);
                }
            }),
            // Click anywhere else and it goes, like Spotlight.
            cx.observe_window_activation(window, |_, window, cx| {
                if !window.is_window_active() {
                    cx.emit(Dismissed);
                }
            }),
            // Light or dark, as the system is.
            cx.observe_window_appearance(window, |_, window, cx| {
                theme::refresh(theme::is_dark(window.appearance()), cx);
                cx.notify();
            }),
        ];
        let (tx, mut rx) = mpsc::unbounded();
        cx.spawn(async move |this, cx| {
            while let Some(msg) = rx.next().await {
                if this.update(cx, |this, cx| this.take(msg, cx)).is_err() {
                    break;
                }
            }
        })
        .detach();
        // Ages ("now", "2m") move on without anything happening.
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(Duration::from_secs(30)).await;
                if this.update(cx, |_, cx| cx.notify()).is_err() {
                    break;
                }
            }
        })
        .detach();
        Spotlight {
            backend,
            input,
            view: View::default(),
            pending: vec![],
            next_pending: 1,
            selected: None,
            away: None,
            notice: None,
            loaded: false,
            traced: vec![],
            focus: cx.focus_handle(),
            to_self: tx,
            _subscriptions: subscriptions,
        }
    }

    /// Where the hub's view and changes go: [`follow`] feeds it in the app; tests feed it
    /// themselves.
    pub fn feed(&self) -> mpsc::UnboundedSender<FromHub> {
        self.to_self.clone()
    }

    /// Put the cursor in the prompt.
    pub fn focus_prompt(&self, window: &mut Window, cx: &mut App) {
        self.prompt_focus(cx).focus(window, cx);
    }

    /// The prompt's focus.
    pub fn prompt_focus(&self, cx: &App) -> FocusHandle {
        self.input.focus_handle(cx)
    }

    /// Show `notice` above the list, or nothing.
    pub fn show_notice(&mut self, notice: Option<SharedString>, cx: &mut Context<Self>) {
        self.notice = notice;
        cx.notify();
    }

    /// The rows shown, newest first, as (what you said, what its right side says).
    pub fn shown(&self) -> Vec<(String, String)> {
        let now = now_ms();
        self.rows(now).map(|(text, state)| (text.to_string(), state.label(now).to_string())).collect()
    }

    /// Every row, newest first: what you sent that isn't confirmed yet, then what the hub kept.
    fn rows(&self, now: i64) -> impl Iterator<Item = (SharedString, RowState<'_>)> {
        let pending = self.pending.iter().rev().map(move |p| {
            let state = match &p.failed {
                Some(why) => RowState::Failed(why),
                None if now - p.at < SLOW_MS => RowState::Kept(p.at),
                None => RowState::Sending,
            };
            (p.text.clone(), state)
        });
        let kept = self.view.requests.iter().map(|r| (SharedString::from(Arc::clone(&r.text)), RowState::Kept(r.at)));
        pending.chain(kept)
    }

    fn take(&mut self, msg: FromHub, cx: &mut Context<Self>) {
        match msg {
            FromHub::Loaded(view) => {
                self.view = view;
                self.loaded = true;
                self.away = None;
            }
            FromHub::Patch(p) => {
                if let (Some(_), Some(r)) = (trace_file(), &p.value) {
                    self.traced.push(r.at);
                }
                self.pending.retain(|x| x.key.as_deref() != Some(p.key.as_str()));
                self.view.apply(&p);
                self.away = None;
            }
            FromHub::Away(why) => self.away = Some(why),
            FromHub::Sent { pending, result } => match result {
                Ok(key) => {
                    if self.view.requests.iter().any(|r| r.key == key) {
                        self.pending.retain(|x| x.id != pending);
                    } else if let Some(p) = self.pending.iter_mut().find(|x| x.id == pending) {
                        p.key = Some(key);
                    }
                }
                Err(why) => {
                    if let Some(p) = self.pending.iter_mut().find(|x| x.id == pending) {
                        p.failed = Some(why);
                    }
                }
            },
        }
        self.clamp_selection();
        cx.notify();
    }

    /// Send what's in the prompt: it shows at once, and the prompt is ready for the next.
    fn send(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let text = self.input.read(cx).value().trim().to_string();
        if text.is_empty() {
            return;
        }
        self.input.update(cx, |s, cx| s.set_value("", window, cx));
        let id = self.next_pending;
        self.next_pending += 1;
        self.pending.push(Pending {
            id,
            text: SharedString::from(text.clone()),
            at: now_ms(),
            key: None,
            failed: None,
        });
        self.selected = None;
        let backend = Arc::clone(&self.backend);
        let tx = self.to_self.clone();
        cx.background_executor()
            .spawn(async move {
                let result = backend.say(&text).map(|r| r.key).map_err(|e| format!("{e:#}"));
                let _ = tx.unbounded_send(FromHub::Sent { pending: id, result });
            })
            .detach();
        // If it's still not confirmed by then, the row says so.
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(Duration::from_millis(SLOW_MS.unsigned_abs() + 50)).await;
            let _ = this.update(cx, |_, cx| cx.notify());
        })
        .detach();
        cx.notify();
    }

    fn row_count(&self) -> usize {
        self.pending.len() + self.view.requests.len()
    }

    fn clamp_selection(&mut self) {
        let n = self.row_count();
        self.selected = self.selected.filter(|_| n > 0).map(|i| i.min(n - 1));
    }

    fn on_key(&mut self, ev: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let k = &ev.keystroke;
        if k.modifiers.modified() {
            return;
        }
        match k.key.as_str() {
            "escape" => {
                cx.stop_propagation();
                if self.selected.is_some() {
                    self.selected = None;
                } else if !self.input.read(cx).value().is_empty() {
                    self.input.update(cx, |s, cx| s.set_value("", window, cx));
                } else {
                    cx.emit(Dismissed);
                }
                cx.notify();
            }
            "down" if self.row_count() > 0 => {
                cx.stop_propagation();
                self.selected = Some(self.selected.map_or(0, |i| (i + 1).min(self.row_count() - 1)));
                cx.notify();
            }
            "up" if self.selected.is_some() => {
                cx.stop_propagation();
                self.selected = self.selected.and_then(|i| i.checked_sub(1));
                cx.notify();
            }
            _ => {}
        }
    }
}

/// Follow the hub on a thread of its own: load the view, then send every change to `feed`; when
/// the connection drops, say so, wait, and resume from the last cursor. The thread ends when the
/// panel is gone.
pub fn follow(hub: pico_client::Client, feed: mpsc::UnboundedSender<FromHub>) -> std::io::Result<()> {
    std::thread::Builder::new().name("pico-stream".into()).spawn(move || follow_on(&hub, &feed)).map(drop)
}

fn follow_on(hub: &pico_client::Client, tx: &mpsc::UnboundedSender<FromHub>) {
    const FIRST_WAIT: Duration = Duration::from_millis(250);
    const LONGEST_WAIT: Duration = Duration::from_secs(5);
    let mut cursor = None;
    let mut wait = FIRST_WAIT;
    while !tx.is_closed() {
        let from = match cursor {
            Some(c) => c,
            None => match hub.view() {
                Ok(v) => {
                    let c = v.cursor;
                    let _ = tx.unbounded_send(FromHub::Loaded(v));
                    c
                }
                Err(e) => {
                    let _ = tx.unbounded_send(FromHub::Away(format!("{e:#}")));
                    std::thread::sleep(wait);
                    wait = (wait * 2).min(LONGEST_WAIT);
                    continue;
                }
            },
        };
        let mut last = from;
        let result = hub.stream(from, |p| {
            last = p.cursor;
            wait = FIRST_WAIT;
            tx.unbounded_send(FromHub::Patch(p)).is_ok()
        });
        cursor = Some(last);
        if let Err(e) = result
            && !tx.is_closed()
        {
            let _ = tx.unbounded_send(FromHub::Away(format!("{e:#}")));
        }
        std::thread::sleep(wait);
        wait = (wait * 2).min(LONGEST_WAIT);
    }
}

impl Focusable for Spotlight {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Render for Spotlight {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if let Some(path) = trace_file().filter(|_| !self.traced.is_empty()) {
            let said = std::mem::take(&mut self.traced);
            window.on_next_frame(move |_, _| {
                let now = now_ms();
                let lines: String = said.iter().map(|at| format!("{}\n", now - at)).collect();
                let written = std::fs::OpenOptions::new()
                    .create(true)
                    .append(true)
                    .open(path)
                    .and_then(|mut f| std::io::Write::write_all(&mut f, lines.as_bytes()));
                if let Err(e) = written {
                    tracing::warn!("can't write the trace: {e}");
                }
            });
        }
        let look = cx.try_global::<Look>().cloned().unwrap_or_default();
        let k = look.colors;
        let now = now_ms();
        let rows: Vec<AnyElement> = self
            .rows(now)
            .enumerate()
            .map(|(i, (text, state))| row(&look, i, text, &state, self.selected == Some(i), now))
            .collect();
        let empty = rows.is_empty() && self.loaded;

        let panel = div()
            .id("spotlight")
            .key_context("Spotlight")
            .track_focus(&self.focus)
            .capture_key_down(cx.listener(Self::on_key))
            // A click on the panel stays in it; one beside it, in the room for its shadow, puts
            // it away like a click anywhere else.
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .size_full()
            .flex()
            .flex_col()
            .shadow(shadow(look.dark))
            .bg(k.panel)
            .text_color(k.text)
            .font_family(look.font.clone())
            .border_1()
            .border_color(k.border_strong)
            .rounded(look.radius(Element::Window))
            .overflow_hidden()
            .child(
                div().px(px(space::L)).py(px(space::M)).text_size(look.prompt).child(
                    Input::new(&self.input)
                        .id("prompt")
                        .aria_label("Tell Pico")
                        .appearance(false)
                        .cleanable(false)
                        .large()
                        .text_size(look.prompt)
                        .line_height(relative(ui::FIELD_LINE))
                        // As tall as its line, not the size preset's fixed height.
                        .h_auto(),
                ),
            )
            .child(div().h(px(1.)).bg(k.border))
            .when_some(self.notice.clone(), |el, notice| {
                el.child(div().px(px(space::L)).py(px(space::S)).text_size(look.small).text_color(k.red).child(notice))
            })
            .when_some(self.away.as_ref(), |el, why| {
                el.child(
                    div()
                        .px(px(space::L))
                        .py(px(space::S))
                        .text_size(look.small)
                        .text_color(k.muted)
                        .child(SharedString::from(format!("○ can't reach the hub, trying again ({why})"))),
                )
            })
            .child(
                div()
                    .id("requests")
                    .flex_1()
                    .overflow_y_scroll()
                    .p(px(space::S))
                    .flex()
                    .flex_col()
                    .gap(px(2.))
                    .children(rows)
                    .when(empty, |el| {
                        el.child(
                            div()
                                .p(px(space::M))
                                .text_size(look.body)
                                .text_color(k.dim)
                                .child("What you tell Pico shows here."),
                        )
                    }),
            );
        div()
            .id("spotlight-room")
            .size_full()
            .p(px(SHADOW_ROOM))
            .on_mouse_down(MouseButton::Left, cx.listener(|_, _, _, cx| cx.emit(Dismissed)))
            .child(panel)
    }
}

/// The panel's shadows, as (drop, blur) in points: a soft one under it and a close one at its
/// edge. Pico draws them: macOS's shadow for a shaped window outlines it with a hard dark edge.
const SHADOWS: [(f32, f32); 2] = [(3., 8.), (1., 2.)];

/// Room around the panel, inside its window, for all of its shadow: GPUI spreads a blur to three
/// times its radius, and a shadow cut off at the window's edge shows as a line.
pub const SHADOW_ROOM: f32 = SHADOWS[0].0 + SHADOWS[0].1 * 3. + 1.;

/// The panel's shadows, deeper on dark backgrounds.
fn shadow(dark: bool) -> Vec<BoxShadow> {
    let alphas = if dark { [0.45, 0.3] } else { [0.10, 0.08] };
    SHADOWS
        .iter()
        .zip(alphas)
        .map(|(&(drop, blur), alpha)| BoxShadow {
            color: hsla(0., 0., 0., alpha),
            offset: point(px(0.), px(drop)),
            blur_radius: px(blur),
            spread_radius: px(0.),
            inset: false,
        })
        .collect()
}

/// Where to log how long rows from the hub took to be drawn, when measuring: `PICO_TRACE_FILE`.
fn trace_file() -> Option<&'static std::path::Path> {
    static FILE: std::sync::OnceLock<Option<std::path::PathBuf>> = std::sync::OnceLock::new();
    FILE.get_or_init(|| std::env::var_os("PICO_TRACE_FILE").map(std::path::PathBuf::from)).as_deref()
}

/// How long a message may wait for the hub before its row says "sending".
const SLOW_MS: i64 = 1000;

/// Where a row stands.
enum RowState<'a> {
    /// Sent; the hub hasn't confirmed it yet.
    Sending,
    /// The hub didn't take it, and why.
    Failed(&'a str),
    /// Kept by the hub, at this time.
    Kept(i64),
}

impl RowState<'_> {
    /// What the row's right side says.
    fn label(&self, now: i64) -> SharedString {
        match self {
            RowState::Sending => "sending".into(),
            RowState::Failed(why) => format!("couldn't send: {why}").into(),
            RowState::Kept(at) => ago(*at, now).into(),
        }
    }
}

/// One line: a dot, what you said, and how long ago (or how it's going).
fn row(look: &Look, i: usize, text_: SharedString, state: &RowState<'_>, selected: bool, now: i64) -> AnyElement {
    let k = &look.colors;
    let kept = matches!(state, RowState::Kept(_));
    let status_color = if matches!(state, RowState::Failed(_)) { k.red } else { k.dim };
    let status = state.label(now);
    div()
        .id(("request", i))
        .flex()
        .items_center()
        .gap(px(space::S + 2.))
        .px(px(space::M))
        .py(px(7.))
        .rounded(look.radius(Element::Row))
        .when(selected, |el| el.bg(k.selected))
        .child(
            div()
                .size(px(6.))
                .flex_none()
                .rounded_full()
                .when(kept, |el| el.bg(k.accent))
                .when(!kept, |el| el.border_1().border_color(k.accent)),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .text_size(look.body)
                .text_color(if kept { k.text } else { k.muted })
                .child(text_),
        )
        .child(div().flex_none().text_size(look.small).text_color(status_color).child(status))
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_panels_window_holds_all_of_its_shadow() {
        for (drop, blur) in SHADOWS {
            assert!(drop + blur * 3. <= SHADOW_ROOM, "a shadow of blur {blur} would be cut at the window's edge");
        }
    }
}
