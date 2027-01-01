//! The foot of the home's panel: a unified habit dock with the bottle on the left, and beside it
//! either Mavie's reply to a bottle (with undo) or the way to the evening's Meal Question.

use crate::{
    app::Backend,
    components::QuietAction,
    i18n::*,
    meals::WayToMealsButton,
    pages::Pages,
    water::{BottleButton, words},
};
use leptos::{html, prelude::*};
use mavie_rules::{BOTTLE_UNDO_OFFERED_FOR, BottleResponse, WayToMeals};

/// Only for a home that has a screen.
#[component]
pub fn Foot(
    backend: Backend,
    way_to_meals: Memo<Option<WayToMeals>>,
    is_changing_meals: RwSignal<bool>,
    pages: Pages,
) -> impl IntoView {
    let i18n = use_i18n();
    let response = backend.bottle_response;
    let button = NodeRef::<html::Button>::new();
    let ending = StoredValue::new(None::<TimeoutHandle>);
    let stop = move || {
        if let Some(ending) = ending.try_update_value(Option::take).flatten() {
            ending.clear();
        }
    };
    // Each bottle begins it anew, also with the same words. So does a save that failed, because
    // the foot was gone meanwhile.
    Effect::new(move |_| {
        stop();
        if response.get().is_some() {
            let end = move || response.set(None);
            ending.set_value(set_timeout_with_handle(end, BOTTLE_UNDO_OFFERED_FOR).ok());
        }
    });
    on_cleanup(stop);

    let has_response = Memo::new(move |_| response.with(Option::is_some));
    let undo = move |_| {
        // It goes away with the words.
        if let Some(button) = button.get_untracked() {
            _ = button.focus();
        }
        let screen = backend.screen;
        if let Some(undo) = screen.with_untracked(|screen| screen.as_ref()?.undo_bottle()) {
            backend.act(undo);
        }
    };
    // Room for whichever bottle reply is longest, with its undo. So nothing above moves when
    // one comes or goes, whatever the size of the text.
    let room = BottleResponse::ALL.map(|response| {
        view! {
            <div class="invisible px-2.5 py-1" aria-hidden="true">
                <p class="text-small leading-snug font-medium text-pretty">
                    {words(i18n, response)}
                </p>
                <span class="-my-2.5 block min-h-11"></span>
            </div>
        }
    });
    view! {
        <div
            data-foot
            // The bottle stays on the left and keeps its place even while Mavie answers it.
            // At very large text sizes, the right slot wraps cleanly above the bottle.
            class="flex animate-appear flex-wrap-reverse items-stretch gap-2.5 border-t border-line pt-2"
        >
            <BottleButton backend node_ref=button />
            <div class="grid min-w-0 flex-1 basis-36 items-stretch *:col-start-1 *:row-start-1">
                {room.collect_view()}
                <div
                    class="flex items-stretch"
                    class:invisible=has_response
                    class:pointer-events-none=has_response
                    inert=has_response
                >
                    {move || {
                        way_to_meals
                            .get()
                            .map(|way| {
                                view! {
                                    <WayToMealsButton way is_changing=is_changing_meals pages />
                                }
                            })
                    }}
                </div>
                <div
                    class="flex flex-col justify-center rounded-card px-2.5 py-1"
                    class=("bg-card/65", has_response)
                    class:pointer-events-none=move || !has_response.get()
                >
                    <p role="status" class="text-small leading-snug font-medium text-pretty">
                        {move || {
                            response
                                .get()
                                .map(|response| {
                                    view! {
                                        <span class="block animate-rise">
                                            {words(i18n, response)}
                                        </span>
                                    }
                                })
                        }}
                    </p>
                    <Show when=move || has_response.get()>
                        // Above the words, whose movement would put them over its upper edge.
                        <div class="relative -my-2.5 -ml-2.5 text-tint">
                            <QuietAction
                                attr:aria-label=t_string!(i18n, water.undo_bottle)
                                attr:aria-disabled=move || backend.busy.get().to_string()
                                label=t_string!(i18n, water.undo)
                                on_tap=undo
                            />
                        </div>
                    </Show>
                </div>
            </div>
        </div>
    }
}
