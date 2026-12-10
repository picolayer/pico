//! Pico's controls, one of each, drawn from the [`Look`] so theme, font and corners apply to them
//! everywhere (docs/model.md → Design language).

use crate::config::Element;
use crate::theme::{Look, space};
use gpui_kit::assets::IconName;
use gpui_kit::component::Icon;
use gpui_kit::{
    AnyElement, App, ClickEvent, ElementId, InteractiveElement as _, IntoElement, ParentElement as _, Pixels,
    SharedString, StatefulInteractiveElement as _, Styled as _, TestSupportExt as _, Window, div,
    prelude::FluentBuilder as _, px,
};
use std::rc::Rc;

/// The height of every control.
pub const CONTROL_HEIGHT: f32 = 26.;

/// A text field's line height, relative to its text, so the field and its caret grow with the
/// text size (gpui-component fixes it at 20 points).
pub const FIELD_LINE: f32 = 1.3;

/// The width a stepper keeps for its value, whatever it says, so its buttons never move.
const STEPPER_VALUE: f32 = 104.;

/// The corner radius of something set `by` points inside a shape of radius `r`, so the two curves
/// run alongside each other (concentric).
pub fn inset(r: Pixels, by: f32) -> Pixels {
    if r > px(by) { r - px(by) } else { px(0.) }
}

/// An on/off switch.
pub fn switch(
    id: impl Into<ElementId>,
    on: bool,
    look: &Look,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> AnyElement {
    let k = &look.colors;
    let r = look.radius(Element::Control);
    div()
        .id(id)
        .test_support()
        .w(px(34.))
        .h(px(20.))
        .p(px(2.))
        .flex()
        .when(on, |el| el.justify_end())
        .rounded(r)
        .bg(if on { k.accent } else { k.border_strong })
        .cursor_pointer()
        .on_click(on_click)
        .child(div().size(px(16.)).rounded(inset(r, 2.)).bg(k.panel))
        .into_any_element()
}

/// One of a few short choices, side by side.
pub fn segmented(
    id: impl Into<SharedString>,
    options: &[&'static str],
    selected: usize,
    look: &Look,
    on_select: impl Fn(usize, &mut Window, &mut App) + 'static,
) -> AnyElement {
    let k = &look.colors;
    let r = look.radius(Element::Control);
    let on_select = Rc::new(on_select);
    let id: SharedString = id.into();
    div()
        .id(id.clone())
        .flex()
        .p(px(2.))
        .gap(px(2.))
        .rounded(r)
        .bg(k.raised)
        .border_1()
        .border_color(k.border)
        .children(options.iter().enumerate().map(|(i, label)| {
            let on_select = Rc::clone(&on_select);
            div()
                .id(SharedString::from(format!("{id}-{i}")))
                .test_support()
                .h(px(CONTROL_HEIGHT - 6.))
                .px(px(space::M))
                .flex()
                .items_center()
                // Inside a border and 2 points of padding.
                .rounded(inset(r, 3.))
                .text_size(look.small)
                .cursor_pointer()
                .when(i == selected, |el| el.bg(k.selected).text_color(k.text))
                .when(i != selected, |el| el.text_color(k.muted))
                .on_click(move |_, window, cx| on_select(i, window, cx))
                .child(*label)
        }))
        .into_any_element()
}

/// A value with a step down and a step up.
pub fn stepper(
    id: impl Into<SharedString>,
    value: SharedString,
    dim: bool,
    look: &Look,
    on_step: impl Fn(bool, &mut Window, &mut App) + 'static,
) -> AnyElement {
    let k = &look.colors;
    let on_step = Rc::new(on_step);
    let id: SharedString = id.into();
    let step = |up: bool, icon: IconName| {
        let on_step = Rc::clone(&on_step);
        let name = SharedString::from(format!("{id}-{}", if up { "up" } else { "down" }));
        icon_button(name, icon, look, move |_, window, cx| on_step(up, window, cx))
    };
    div()
        .id(id.clone())
        .flex()
        .items_center()
        .gap(px(space::XS))
        .child(step(false, IconName::Minus))
        .child(
            div()
                .w(px(STEPPER_VALUE))
                .flex()
                .justify_center()
                .text_size(look.small)
                .text_color(if dim { k.dim } else { k.text })
                .child(value),
        )
        .child(step(true, IconName::Plus))
        .into_any_element()
}

/// A small square button with an icon.
pub fn icon_button(
    id: impl Into<ElementId>,
    icon: IconName,
    look: &Look,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> AnyElement {
    let k = &look.colors;
    div()
        .id(id)
        .test_support()
        .size(px(CONTROL_HEIGHT))
        .flex()
        .items_center()
        .justify_center()
        .rounded(look.radius(Element::Control))
        .border_1()
        .border_color(k.border)
        .text_color(k.muted)
        .cursor_pointer()
        .hover(|s| s.bg(k.raised).text_color(k.text))
        .on_click(on_click)
        .child(Icon::new(icon).size(px(13.)))
        .into_any_element()
}

/// A button with words on it; one that isn't `enabled` shows dimmed and does nothing.
pub fn button(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    enabled: bool,
    look: &Look,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> AnyElement {
    let k = &look.colors;
    div()
        .id(id)
        .test_support()
        .h(px(CONTROL_HEIGHT))
        .px(px(space::M))
        .flex()
        .items_center()
        .rounded(look.radius(Element::Control))
        .border_1()
        .border_color(k.border_strong)
        .bg(k.raised)
        .text_size(look.small)
        .when(enabled, |el| el.text_color(k.text).cursor_pointer().hover(|s| s.bg(k.selected)).on_click(on_click))
        .when(!enabled, |el| el.text_color(k.dim))
        .child(label.into())
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_inset_shape_runs_alongside_its_outer_curve() {
        assert_eq!(inset(px(8.), 2.), px(6.));
        assert_eq!(inset(px(1.), 2.), px(0.), "never below square");
        assert_eq!(inset(px(9999.), 2.), px(9997.), "a pill inside a pill");
    }
}
