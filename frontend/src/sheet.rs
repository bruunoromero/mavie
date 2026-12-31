//! What every half sheet over the home or a page is in.

use crate::{
    components::{Icon, IconButton},
    drags::Drags,
    fuel_editor::{focus, focus_unless_typing},
    i18n::*,
    keyboard::covered_by_keyboard,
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
/// seen around it. What is in it scrolls below its bar, and all of it stays above the keyboard. A
/// tap on the X or elsewhere, Escape and pulling it down close it, except while `is_busy`, and give
/// the focus back to what had it.
///
/// `is_open` is a memo, so that a change of what is in it never makes it rise again. Whoever opens
/// it takes what is behind it out of reach.
#[component]
pub fn Sheet(
    is_open: Memo<bool>,
    /// Of the title in it, which names it.
    title_id: &'static str,
    /// In its bar, for one whose content doesn't begin with a title.
    #[prop(optional, into)]
    title: Option<Signal<String>>,
    /// Whether it always reaches up as far as it can, because what is in it comes and goes.
    #[prop(optional)]
    is_tall: bool,
    /// The X, for a [`Confirmation`](crate::confirmation::Confirmation) that comes out of it.
    #[prop(optional)]
    cross: NodeRef<html::Button>,
    /// What completes it, across from the X.
    #[prop(optional, into)]
    trailing: ViewFn,
    /// What went wrong, in view above what scrolls.
    #[prop(optional, into)]
    notice: ViewFn,
    /// A control that floats over the end of what scrolls.
    #[prop(optional, into)]
    foot: Option<ViewFn>,
    dialog: NodeRef<html::Div>,
    is_busy: RwSignal<bool>,
    /// Whether `on_close` asks before it closes. Pulled down, the sheet then goes back first.
    #[prop(optional, into)]
    asks_first: Signal<bool>,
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
    let stays = Signal::derive(move || is_busy.get() || asks_first.get());
    let children = StoredValue::new(children);
    let (trailing, notice) = (StoredValue::new(trailing), StoredValue::new(notice));
    let foot = StoredValue::new(foot);
    let sheet = move || {
        is_open.get().then(|| {
            let content = children.with_value(|children| children());
            let (trailing, notice) = (
                trailing.with_value(ViewFn::run),
                notice.with_value(ViewFn::run),
            );
            let foot = foot.with_value(|foot| foot.as_ref().map(ViewFn::run));
            view! {
                <Opened title_id title is_tall cross trailing notice foot dialog is_busy stays on_close=close>
                    {content}
                </Opened>
            }
        })
    };
    view! { <Portal>{sheet}</Portal> }
}

#[component]
fn Opened(
    title_id: &'static str,
    #[prop(optional_no_strip)] title: Option<Signal<String>>,
    is_tall: bool,
    cross: NodeRef<html::Button>,
    trailing: AnyView,
    notice: AnyView,
    #[prop(optional_no_strip)] foot: Option<AnyView>,
    dialog: NodeRef<html::Div>,
    is_busy: RwSignal<bool>,
    stays: Signal<bool>,
    on_close: Callback<()>,
    children: Children,
) -> impl IntoView {
    let i18n = use_i18n();
    keep_focus(dialog, on_close);
    let drags = Drags::new(dialog, None, RwSignal::new(false), stays, on_close);
    Effect::new(move |_| {
        if let Some(dialog) = dialog.get() {
            focus_first(dialog);
        }
    });
    let covered = covered_by_keyboard();
    let clear_of = |covered: f64| format!("calc({covered}px + var(--spacing) * 2)");
    let scrolls = if foot.is_some() {
        "min-h-0 touch-pan-y scroll-pb-24 overflow-y-auto px-4 pt-2 pb-24"
    } else {
        "min-h-0 touch-pan-y overflow-y-auto px-4 pt-2 pb-[max(--spacing(5),env(safe-area-inset-bottom))]"
    };
    view! {
        <div
            class="fixed inset-0 z-20 flex touch-none flex-col items-center justify-end p-2"
            style:padding-top=move || clear_of(covered.get().above)
            style:padding-bottom=move || clear_of(covered.get().below)
        >
            <div
                class="pointer-events-none absolute inset-0 animate-appear bg-dim data-[is-leaving=true]:animate-vanish"
                data-is-leaving=move || drags.is_leaving().to_string()
                aria-hidden="true"
            ></div>
            <Elsewhere on_tap=on_close />
            <div
                node_ref=dialog
                data-sheet=""
                role="dialog"
                aria-modal="true"
                aria-labelledby=title_id
                data-is-tall=is_tall.to_string()
                class="relative isolate flex max-h-[calc(100%-10dvh+--spacing(4))] data-[is-tall=true]:h-[90dvh] w-full max-w-half-sheet animate-slide-up flex-col overflow-hidden rounded-half-sheet bg-sheet shadow-lifted"
                on:touchstart=move |event| drags.began(&event)
                on:touchmove=move |event| drags.moved(&event)
                on:touchend=move |event| drags.ended(&event)
                on:touchcancel=move |_| drags.give_up()
            >
                <div
                    data-bar=""
                    class="@container relative z-10 grid shrink-0 grid-cols-[1fr_auto_1fr] items-center gap-2 px-4 pt-4 pb-2 before:pointer-events-none before:absolute before:inset-x-0 before:top-0 before:-bottom-2 before:-z-10 before:bg-linear-to-b before:from-sheet before:from-70% before:to-transparent"
                >
                    <IconButton
                        attr:data-dismiss=""
                        attr:disabled=is_busy
                        class="glass"
                        icon=Icon::Close
                        label=t_string!(i18n, close)
                        on_tap=move |_| on_close.run(())
                        {..}
                        node_ref=cross
                    />
                    {title
                        .map(|title| {
                            view! {
                                <h1
                                    id=title_id
                                    class="min-w-0 text-center text-lead font-semibold wrap-anywhere @max-[19rem]:text-small"
                                >
                                    {title}
                                </h1>
                            }
                        })}
                    <div class="col-start-3 justify-self-end">{trailing}</div>
                </div>
                {notice}
                <div class=scrolls>{children()}</div>
                {foot
                    .map(|foot| {
                        view! {
                            <div class="pointer-events-none absolute inset-x-0 bottom-0 z-10 px-4 pt-2.5 pb-5 *:pointer-events-auto before:pointer-events-none before:absolute before:inset-x-0 before:-top-4 before:bottom-0 before:-z-10 before:bg-linear-to-t before:from-sheet before:from-45% before:to-transparent">
                                {foot}
                            </div>
                        }
                    })}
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

/// Once what is about to change in `dialog` is there. A field in it that the owner is in by then
/// keeps the focus, but not one behind it.
pub fn focus_first(dialog: HtmlDivElement) {
    request_animation_frame(move || {
        if let Ok(Some(first)) = dialog.query_selector("button:not([disabled])") {
            let first = first.unchecked_ref();
            if dialog.contains(document().active_element().as_deref()) {
                focus_unless_typing(first);
            } else {
                focus(first);
            }
        }
    });
}

/// Escape closes what is in `dialog`, and Tab goes around in it, for as long as it is there and
/// nothing else lies over it.
pub fn keep_focus(dialog: NodeRef<html::Div>, on_close: Callback<()>) {
    let key = window_event_listener(ev::keydown, move |event| {
        let dialog = dialog.get_untracked();
        if dialog.as_ref().is_some_and(|it| it.has_attribute("inert")) {
            return;
        }
        if event.key() == "Escape" {
            event.prevent_default();
            on_close.run(());
            return;
        }
        if event.key() == "Tab"
            && let Some(dialog) = dialog
            && let Ok(controls) = dialog.query_selector_all("button:not([disabled]), input")
        {
            let count = controls.length();
            if count == 0 {
                return;
            }
            let active = document().active_element();
            let current = (0..count).find(|&index| {
                controls.get(index).is_some_and(|node| {
                    node.is_same_node(active.as_deref().map(JsCast::unchecked_ref))
                })
            });
            let next = match current {
                Some(index) if event.shift_key() => (index + count - 1) % count,
                Some(index) => (index + 1) % count,
                None if event.shift_key() => count - 1,
                None => 0,
            };
            if let Some(target) = controls.get(next) {
                event.prevent_default();
                // It may be out of sight in what scrolls.
                _ = target.unchecked_ref::<HtmlElement>().focus();
            }
        }
    });
    on_cleanup(move || key.remove());
}
