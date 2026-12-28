//! Reusable iOS-style bottom Action Sheet for destructive and multi-choice confirmations.

use crate::{fuel_editor::focus, page_frame::FRAME_ID, status_bar::TopEdge};
use leptos::{
    ev, html,
    portal::Portal,
    prelude::*,
    wasm_bindgen::JsCast,
    web_sys::{Element, MouseEvent},
};

const TITLE_ID: &str = "action-sheet-title";

/// A bottom modal sheet with grouped choices and a detached cancel button, rendered above the app
/// while dimming and marking the underlying pages inert.
#[component]
pub fn ActionSheet(
    open: RwSignal<bool>,
    title: &'static str,
    cancel_label: &'static str,
    #[prop(into)] on_cancel: Callback<()>,
    children: ChildrenFn,
) -> impl IntoView {
    let edge = expect_context::<TopEdge>();
    let page = StoredValue::new_local(None::<Element>);
    let active = StoredValue::new(false);
    let restore = move || {
        if active.try_get_value() != Some(true) {
            return;
        }
        active.set_value(false);
        if let Some(frame) = page.try_update_value(Option::take).flatten() {
            _ = frame.remove_attribute("inert");
        }
        _ = edge.is_dimmed.try_set(false);
    };
    Effect::new(move |_| {
        if open.get() {
            if !active.get_value() {
                active.set_value(true);
                let frame = document().get_element_by_id(FRAME_ID);
                if let Some(frame) = &frame {
                    _ = frame.set_attribute("inert", "");
                }
                page.set_value(frame);
                edge.is_dimmed.set(true);
            }
        } else {
            restore();
        }
    });
    on_cleanup(restore);

    // Restore inert before `on_cancel` so callers can synchronously focus a field during the tap.
    let dismiss = Callback::new(move |()| {
        restore();
        on_cancel.run(());
    });
    let children = StoredValue::new(children);
    let sheet = move || {
        open.get().then(|| {
            let actions = children.with_value(|children| children());
            view! {
                <div class="pointer-events-none fixed inset-0 z-20 animate-appear bg-dim backdrop-blur-dim transition-opacity"></div>
                <Sheet title cancel_label on_cancel=dismiss>
                    {actions}
                </Sheet>
            }
        })
    };

    view! { <Portal>{sheet}</Portal> }
}

#[component]
fn Sheet(
    title: &'static str,
    cancel_label: &'static str,
    on_cancel: Callback<()>,
    children: Children,
) -> impl IntoView {
    let dialog = NodeRef::<html::Div>::new();
    Effect::new(move |_| {
        if let Some(dialog) = dialog.get()
            && let Ok(Some(first)) = dialog.query_selector("button")
        {
            focus(first.unchecked_ref());
        }
    });
    let key = window_event_listener(ev::keydown, move |event| {
        if event.key() == "Escape" {
            event.prevent_default();
            on_cancel.run(());
        }
    });
    on_cleanup(move || key.remove());

    view! {
        <div class="fixed inset-0 z-20 flex touch-none flex-col justify-end px-3 pb-[max(--spacing(3),env(safe-area-inset-bottom))]">
            <button
                class="absolute inset-0"
                tabindex="-1"
                aria-label=cancel_label
                on:click=move |_| on_cancel.run(())
            ></button>
            <div
                node_ref=dialog
                role="dialog"
                aria-modal="true"
                aria-labelledby=TITLE_ID
                class="relative mx-auto w-full max-w-app animate-slide-up"
            >
                <div class="divide-y divide-line overflow-hidden rounded-card bg-sheet shadow-lifted">
                    <p id=TITLE_ID class="px-4 py-3 text-center text-small text-pretty opacity-75">
                        {title}
                    </p>
                    {children()}
                </div>
                <div class="mt-2 overflow-hidden rounded-card bg-sheet shadow-lifted">
                    <button
                        class="pressable-row min-h-14 w-full px-4 py-2 text-center text-lead font-semibold -outline-offset-3"
                        on:click=move |_| on_cancel.run(())
                    >
                        {cancel_label}
                    </button>
                </div>
            </div>
        </div>
    }
}

/// One choice inside an [`ActionSheet`].
#[component]
pub fn ActionSheetButton(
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
        <button
            class=format!(
                "pressable-row min-h-14 w-full px-4 py-2 text-center text-lead font-medium -outline-offset-3 {color}"
            )
            on:click=on_tap
        >
            {label}
        </button>
    }
}
