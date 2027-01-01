//! What is asked before something is lost, right at the button that would lose it.

use crate::{
    fuel_editor::focus,
    pages::Pages,
    sheet::{Elsewhere, keep_focus},
};
use leptos::{
    html,
    portal::Portal,
    prelude::*,
    web_sys::{DomRect, Element, MouseEvent},
};

/// What a confirmation can be about: a page, a sheet or the home.
const BEHIND: &str = "#pages, [data-sheet], #home";
const TITLE_ID: &str = "confirmation-title";

/// How a confirmation and the menu of a note look. Where one comes from is up to it.
pub const MENU: &str = "menu-glass pointer-events-auto w-67.5 max-w-full shrink-0 animate-pop touch-pan-y overflow-y-auto rounded-menu p-2";

/// Comes out of the button `source` in a page, a sheet or the home: what would be lost, the
/// answers, and last the one that changes nothing. That gets the focus. A tap elsewhere and Escape
/// do the same as it.
#[component]
pub fn Confirmation(
    open: RwSignal<bool>,
    source: NodeRef<html::Button>,
    #[prop(into)] title: String,
    go_on_label: &'static str,
    #[prop(into)] on_go_on: Callback<()>,
    children: ChildrenFn,
) -> impl IntoView {
    // Out of reach meanwhile.
    let behind = StoredValue::new_local(None::<Element>);
    let restore = move || {
        if let Some(behind) = behind.try_update_value(Option::take).flatten() {
            _ = behind.remove_attribute("inert");
        }
    };
    Effect::new(move |_| {
        if !open.get() {
            restore();
        } else if let Some(source) = source.get_untracked()
            && let Ok(Some(it)) = source.closest(BEHIND)
        {
            _ = it.set_attribute("inert", "");
            behind.set_value(Some(it));
        }
    });
    on_cleanup(restore);

    // Before `on_go_on`, so that it can focus a field during the tap.
    let go_on = Callback::new(move |()| {
        restore();
        on_go_on.run(());
    });
    let children = StoredValue::new(children);
    let title = StoredValue::new(title);
    let confirmation = move || {
        let source = source.get().filter(|_| open.get())?;
        let answers = children.with_value(|children| children());
        let place = source.get_bounding_client_rect();
        Some(view! {
            <Opened place title=title.get_value() go_on_label on_go_on=go_on>
                {answers}
            </Opened>
        })
    };
    view! { <Portal>{confirmation}</Portal> }
}

/// Below the button at `place`, and beginning where that does. Where there is no room for that,
/// the distances give way first, so all of it is always on the screen.
#[component]
fn Opened(
    place: DomRect,
    title: String,
    go_on_label: &'static str,
    on_go_on: Callback<()>,
    children: Children,
) -> impl IntoView {
    let dialog = NodeRef::<html::Div>::new();
    let go_on = NodeRef::<html::Button>::new();
    keep_focus(dialog, on_go_on);
    // Never on an answer that loses something.
    Effect::new(move |_| {
        if let Some(go_on) = go_on.get() {
            focus(&go_on);
        }
    });
    view! {
        <div class="fixed inset-0 z-20 flex touch-none flex-col px-2 pt-2 pb-[max(--spacing(2),env(safe-area-inset-bottom))]">
            <Elsewhere on_tap=on_go_on />
            <div class="shrink-99999" style:flex-basis=format!("{}px", place.bottom())></div>
            <div class="pointer-events-none relative flex min-h-0">
                <div
                    class="shrink-99999"
                    style:flex-basis=format!("calc({}px - var(--spacing) * 2)", place.left())
                ></div>
                <div
                    node_ref=dialog
                    role="dialog"
                    aria-modal="true"
                    aria-labelledby=TITLE_ID
                    class=MENU
                    style:transform-origin=format!("{}px 0", place.width() / 2.)
                >
                    <p id=TITLE_ID class="px-3.5 pt-2 pb-1.5 text-small text-pretty wrap-anywhere">
                        {title}
                    </p>
                    {children()}
                    <button
                        node_ref=go_on
                        class=ANSWER
                        on:click=move |_| on_go_on.run(())
                    >
                        {go_on_label}
                    </button>
                </div>
            </div>
        </div>
    }
}

const ANSWER: &str = "pressable mt-2 min-h-12.5 w-full rounded-half bg-card px-3.5 py-2 text-center font-medium -outline-offset-3";

/// One answer in a [`Confirmation`]. The one that loses something comes first.
#[component]
pub fn ConfirmationButton(
    label: &'static str,
    #[prop(optional)] is_destructive: bool,
    on_tap: impl FnMut(MouseEvent) + 'static,
) -> impl IntoView {
    let color = if is_destructive {
        "text-destructive"
    } else {
        ""
    };
    view! {
        <button class=format!("{ANSWER} {color}") on:click=on_tap>
            {label}
        </button>
    }
}

/// A [`Confirmation`] about deleting something in a page, with one answer that does. It goes with
/// the page.
#[component]
pub fn DeleteConfirmation(
    asks: RwSignal<bool>,
    source: NodeRef<html::Button>,
    #[prop(into)] title: String,
    /// Says that nothing changes.
    keep_label: &'static str,
    delete_label: &'static str,
    /// While something else is on its way, the question stays, or the tap would get lost.
    #[prop(optional, into)]
    busy: Signal<bool>,
    #[prop(into)] on_delete: Callback<()>,
) -> impl IntoView {
    let pages = expect_context::<Pages>();
    let page = untrack(|| pages.current());
    Effect::new(move |_| {
        if pages.current() != page {
            asks.set(false);
        }
    });
    let keep = move |()| {
        asks.set(false);
        if let Some(source) = source.get_untracked() {
            focus(&source);
        }
    };
    let delete = move |_| {
        if !busy.get_untracked() {
            asks.set(false);
            on_delete.run(());
        }
    };
    view! {
        <Confirmation open=asks source title go_on_label=keep_label on_go_on=keep>
            <ConfirmationButton label=delete_label is_destructive=true on_tap=delete />
        </Confirmation>
    }
}
