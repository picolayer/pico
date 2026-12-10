//! The spotlight panel: the prompt, and what you've told Pico, newest first. It draws its own copy
//! of the hub's view, kept current by the live stream; what you send shows at once, and is
//! confirmed when the hub's change arrives.

use crate::backend::Backend;
use crate::theme::{self, Colors, radius, space, text};
use crate::time::{ago, now_ms};
use futures::StreamExt as _;
use futures::channel::mpsc;
use gpui_kit::component::Sizable as _;
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::{
    App, AppContext as _, Context, Entity, FocusHandle, Focusable, InteractiveElement as _, IntoElement, KeyDownEvent,
    ParentElement as _, Render, SharedString, StatefulInteractiveElement as _, Styled as _, Subscription, Window, div,
    prelude::FluentBuilder as _, px,
};
use pico_protocol::{Patch, View};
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

/// What dismissing the panel does.
type OnHide = Box<dyn Fn(&mut Window, &mut App)>;

/// Something you sent that the hub hasn't confirmed yet.
#[derive(Clone, Debug)]
struct Pending {
    id: u64,
    text: SharedString,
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
    loaded: bool,
    focus: FocusHandle,
    to_self: mpsc::UnboundedSender<FromHub>,
    on_hide: Option<OnHide>,
    _subscriptions: Vec<Subscription>,
}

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
            cx.observe_window_activation(window, |this, window, cx| {
                if !window.is_window_active()
                    && let Some(hide) = &this.on_hide
                {
                    hide(window, cx);
                }
            }),
            // Light or dark, as the system is.
            cx.observe_window_appearance(window, |_, window, cx| {
                theme::apply(theme::is_dark(window.appearance()), cx);
                cx.notify();
            }),
        ];
        let (tx, mut rx) = mpsc::unbounded();
        cx.spawn_in(window, async move |this, cx| {
            while let Some(msg) = rx.next().await {
                if this.update_in(cx, |this, window, cx| this.take(msg, window, cx)).is_err() {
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
            loaded: false,
            focus: cx.focus_handle(),
            to_self: tx,
            on_hide: None,
            _subscriptions: subscriptions,
        }
    }

    /// Where the hub's view and changes go: [`follow`] feeds it in the app; tests feed it
    /// themselves.
    pub fn feed(&self) -> mpsc::UnboundedSender<FromHub> {
        self.to_self.clone()
    }

    /// What happens when you dismiss the panel (Esc with nothing typed).
    pub fn on_hide(&mut self, f: impl Fn(&mut Window, &mut App) + 'static) {
        self.on_hide = Some(Box::new(f));
    }

    /// Put the cursor in the prompt.
    pub fn focus_prompt(&self, window: &mut Window, cx: &mut App) {
        self.prompt_focus(cx).focus(window, cx);
    }

    /// The prompt's focus.
    pub fn prompt_focus(&self, cx: &App) -> FocusHandle {
        self.input.focus_handle(cx)
    }

    /// The requests shown, as (text, still sending) pairs, newest first (tests).
    pub fn shown(&self) -> Vec<(String, bool)> {
        self.pending
            .iter()
            .rev()
            .map(|p| (p.text.to_string(), true))
            .chain(self.view.requests.iter().map(|r| (r.text.clone(), false)))
            .collect()
    }

    fn take(&mut self, msg: FromHub, _window: &mut Window, cx: &mut Context<Self>) {
        match msg {
            FromHub::Loaded(view) => {
                self.view = view;
                self.loaded = true;
                self.away = None;
            }
            FromHub::Patch(p) => {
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
        self.pending.push(Pending { id, text: text.clone().into(), key: None, failed: None });
        self.selected = None;
        let backend = self.backend.clone();
        let tx = self.to_self.clone();
        cx.background_executor()
            .spawn(async move {
                let result = backend.say(&text).map(|r| r.key).map_err(|e| format!("{e:#}"));
                let _ = tx.unbounded_send(FromHub::Sent { pending: id, result });
            })
            .detach();
        cx.notify();
    }

    fn rows(&self) -> usize {
        self.pending.len() + self.view.requests.len()
    }

    fn clamp_selection(&mut self) {
        let n = self.rows();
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
                } else if let Some(hide) = &self.on_hide {
                    hide(window, cx);
                }
                cx.notify();
            }
            "down" if self.rows() > 0 => {
                cx.stop_propagation();
                self.selected = Some(self.selected.map_or(0, |i| (i + 1).min(self.rows() - 1)));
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
/// the connection drops, say so, wait, and resume from the last cursor.
pub fn follow(backend: Arc<dyn Backend>, feed: mpsc::UnboundedSender<FromHub>) {
    std::thread::Builder::new()
        .name("pico-stream".into())
        .spawn(move || follow_on(backend.as_ref(), &feed))
        .expect("a thread for the stream");
}

fn follow_on(backend: &dyn Backend, tx: &mpsc::UnboundedSender<FromHub>) {
    let mut cursor = None;
    let mut wait = Duration::from_millis(250);
    loop {
        if tx.is_closed() {
            return;
        }
        let from = match cursor {
            Some(c) => c,
            None => match backend.view() {
                Ok(v) => {
                    let c = v.cursor;
                    let _ = tx.unbounded_send(FromHub::Loaded(v));
                    c
                }
                Err(e) => {
                    let _ = tx.unbounded_send(FromHub::Away(format!("{e:#}")));
                    std::thread::sleep(wait);
                    wait = (wait * 2).min(Duration::from_secs(5));
                    continue;
                }
            },
        };
        let mut last = from;
        let result = backend.stream(from, &mut |p| {
            last = p.cursor;
            wait = Duration::from_millis(250);
            tx.unbounded_send(FromHub::Patch(p)).is_ok()
        });
        cursor = Some(last);
        if tx.is_closed() {
            return;
        }
        if let Err(e) = result {
            let _ = tx.unbounded_send(FromHub::Away(format!("{e:#}")));
        }
        std::thread::sleep(wait);
        wait = (wait * 2).min(Duration::from_secs(5));
    }
}

impl Focusable for Spotlight {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Render for Spotlight {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let dark = theme::is_dark(window.appearance());
        let k = theme::colors(dark);
        let now = now_ms();
        let selected = self.selected;
        let mut rows = vec![];
        for (i, p) in self.pending.iter().rev().enumerate() {
            let status = match &p.failed {
                Some(why) => (SharedString::from(format!("couldn't send: {why}")), k.red),
                None => ("sending".into(), k.dim),
            };
            rows.push(row(&k, i, p.text.clone(), status, selected == Some(i), true));
        }
        let offset = self.pending.len();
        for (i, r) in self.view.requests.iter().enumerate() {
            let at = SharedString::from(ago(r.at, now));
            rows.push(row(&k, offset + i, r.text.clone().into(), (at, k.dim), selected == Some(offset + i), false));
        }
        let empty = rows.is_empty() && self.loaded;

        div()
            .id("spotlight")
            .key_context("Spotlight")
            .track_focus(&self.focus)
            .capture_key_down(cx.listener(Self::on_key))
            .size_full()
            .flex()
            .flex_col()
            .bg(k.panel)
            .text_color(k.text)
            .font_family(theme::FONT)
            .border_1()
            .border_color(k.border_strong)
            .rounded(px(radius::PANEL))
            .overflow_hidden()
            .child(div().px(px(space::L)).py(px(space::M)).text_size(px(text::PROMPT)).child(
                Input::new(&self.input).id("prompt").aria_label("Tell Pico").appearance(false).cleanable(false).large(),
            ))
            .child(div().h(px(1.)).bg(k.border))
            .when_some(self.away.as_ref(), |el, why| {
                el.child(
                    div()
                        .px(px(space::L))
                        .py(px(space::S))
                        .text_size(px(text::SMALL))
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
                                .text_size(px(text::BODY))
                                .text_color(k.dim)
                                .child("What you tell Pico shows here."),
                        )
                    }),
            )
    }
}

/// One line: a dot, what you said, and how long ago (or how it's going).
fn row(
    k: &Colors,
    i: usize,
    text_: SharedString,
    (status, status_color): (SharedString, gpui_kit::Hsla),
    selected: bool,
    pending: bool,
) -> gpui_kit::AnyElement {
    div()
        .id(("request", i))
        .flex()
        .items_center()
        .gap(px(space::S + 2.))
        .px(px(space::M))
        .py(px(7.))
        .rounded(px(radius::ROW))
        .when(selected, |el| el.bg(k.selected))
        .child(
            div()
                .size(px(6.))
                .flex_none()
                .rounded_full()
                .when(pending, |el| el.border_1().border_color(k.accent))
                .when(!pending, |el| el.bg(k.accent)),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .text_size(px(text::BODY))
                .text_color(if pending { k.muted } else { k.text })
                .child(text_),
        )
        .child(div().flex_none().text_size(px(text::SMALL)).text_color(status_color).child(status))
        .into_any_element()
}
