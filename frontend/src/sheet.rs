//! What every half sheet over the home or a page is in.

use crate::{
    components::{Icon, IconButton},
    fuel_editor::focus,
    i18n::*,
    status_bar::TopEdge,
};
use leptos::{
    ev, html,
    portal::Portal,
    prelude::*,
    wasm_bindgen::JsCast,
    web_sys::{HtmlDivElement, HtmlElement},
};

/// Rises from the lower edge and stays clear of all of them, with what is behind it dimmed and
/// seen around it. What is in it scrolls below its bar. A tap on the X or elsewhere and Escape
/// close it, except while `is_busy`, and give the focus back to what had it.
///
/// `is_open` is a memo, so that a change of what is in it never makes it rise again. Whoever opens
/// it takes what is behind it out of reach.
#[component]
pub fn Sheet(
    is_open: Memo<bool>,
    /// Of the title in it, which names it.
    title_id: &'static str,
    dialog: NodeRef<html::Div>,
    is_busy: RwSignal<bool>,
    on_close: Callback<()>,
    children: ChildrenFn,
) -> impl IntoView {
    let edge = expect_context::<TopEdge>();
    let opener = StoredValue::new_local(None::<HtmlElement>);
    Effect::new(move |was_open: Option<bool>| {
        let is_open = is_open.get();
        if is_open {
            let active = document().active_element();
            opener.set_value(active.and_then(|it| it.dyn_into().ok()));
            edge.is_dimmed.set(true);
        } else if was_open == Some(true) {
            edge.is_dimmed.set(false);
            // Wait a frame so that what was behind it is within reach again.
            if let Some(opener) = opener.try_update_value(Option::take).flatten() {
                request_animation_frame(move || focus(&opener));
            }
        }
        is_open
    });
    on_cleanup(move || {
        if is_open.try_get_untracked() == Some(true) {
            _ = edge.is_dimmed.try_set(false);
        }
    });
    let close = Callback::new(move |()| {
        if !is_busy.get_untracked() {
            on_close.run(());
        }
    });
    let children = StoredValue::new(children);
    let sheet = move || {
        is_open.get().then(|| {
            let content = children.with_value(|children| children());
            view! { <Opened title_id dialog is_busy on_close=close>{content}</Opened> }
        })
    };
    view! { <Portal>{sheet}</Portal> }
}

#[component]
fn Opened(
    title_id: &'static str,
    dialog: NodeRef<html::Div>,
    is_busy: RwSignal<bool>,
    on_close: Callback<()>,
    children: Children,
) -> impl IntoView {
    let i18n = use_i18n();
    keep_focus(dialog, on_close);
    Effect::new(move |_| {
        if let Some(dialog) = dialog.get() {
            focus_first(dialog);
        }
    });
    view! {
        <div class="fixed inset-0 z-20 flex touch-none flex-col items-center justify-end p-2">
            <div
                class="pointer-events-none absolute inset-0 animate-appear bg-dim"
                aria-hidden="true"
            ></div>
            <Elsewhere on_tap=on_close />
            <div
                node_ref=dialog
                data-sheet=""
                role="dialog"
                aria-modal="true"
                aria-labelledby=title_id
                class="relative isolate flex max-h-[90dvh] w-full max-w-half-sheet animate-slide-up flex-col overflow-hidden rounded-half-sheet bg-sheet shadow-lifted"
            >
                <div class="relative z-10 shrink-0 px-4 pt-4 before:pointer-events-none before:absolute before:inset-x-0 before:top-0 before:-bottom-4 before:-z-10 before:bg-linear-to-b before:from-sheet before:from-70% before:to-transparent">
                    <IconButton
                        attr:data-dismiss=""
                        attr:disabled=is_busy
                        class="glass"
                        icon=Icon::Close
                        label=t_string!(i18n, close)
                        on_tap=move |_| on_close.run(())
                    />
                </div>
                <div class="min-h-0 touch-pan-y overflow-y-auto px-4 pt-4 pb-[max(--spacing(5),env(safe-area-inset-bottom))]">
                    {children()}
                </div>
            </div>
        </div>
    }
}

/// Everything around a sheet or a confirmation: a tap there only closes it. VoiceOver has the
/// button in it for that.
#[component]
pub fn Elsewhere(on_tap: Callback<()>) -> impl IntoView {
    view! {
        <button
            class="absolute inset-0"
            tabindex="-1"
            aria-hidden="true"
            on:click=move |_| on_tap.run(())
        ></button>
    }
}

/// Once what is about to change in `dialog` is there.
pub fn focus_first(dialog: HtmlDivElement) {
    request_animation_frame(move || {
        if let Ok(Some(first)) = dialog.query_selector("button:not([disabled])") {
            focus(first.unchecked_ref());
        }
    });
}

/// Escape closes what is in `dialog`, and Tab goes around in it, for as long as it is there.
pub fn keep_focus(dialog: NodeRef<html::Div>, on_close: Callback<()>) {
    let key = window_event_listener(ev::keydown, move |event| {
        if event.key() == "Escape" {
            event.prevent_default();
            on_close.run(());
            return;
        }
        if event.key() == "Tab"
            && let Some(dialog) = dialog.get_untracked()
            && let Ok(buttons) = dialog.query_selector_all("button:not([disabled])")
        {
            let count = buttons.length();
            if count == 0 {
                return;
            }
            let active = document().active_element();
            let current = (0..count).find(|&index| {
                buttons.get(index).is_some_and(|node| {
                    node.is_same_node(active.as_deref().map(JsCast::unchecked_ref))
                })
            });
            let next = match current {
                Some(index) if event.shift_key() => (index + count - 1) % count,
                Some(index) => (index + 1) % count,
                None if event.shift_key() => count - 1,
                None => 0,
            };
            if let Some(target) = buttons.get(next) {
                event.prevent_default();
                focus(target.unchecked_ref());
            }
        }
    });
    on_cleanup(move || key.remove());
}
