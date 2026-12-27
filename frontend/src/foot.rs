//! The foot of the home's panel, the same in every situation: the bottle, and beside it a place
//! for a few words.

use crate::{
    app::Backend,
    components::{QuietAction, Quote},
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
    /// The note of the day, where the home shows one.
    note: Memo<Option<String>>,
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
    // Room for whichever answer is the longest, and for the undo. So nothing above moves when
    // one comes or goes, whatever the size of the text.
    let room = BottleResponse::ALL.map(|response| {
        view! { <p class="invisible pb-11" aria-hidden="true">{words(i18n, response)}</p> }
    });
    view! {
        <div
            data-foot
            // The bottle stands on the lower edge, whatever is beside it, and also when that has to
            // go above it because the text is too large.
            class="flex animate-appear flex-wrap-reverse items-start gap-x-3.5 gap-y-2"
        >
            <BottleButton backend node_ref=button />
            <div class="grid min-w-0 grow basis-32 items-center *:col-start-1 *:row-start-1">
                {room.collect_view()}
                <div class:invisible=has_response>
                    {move || {
                        note.get()
                            .map(|text| {
                                view! {
                                    <div class="animate-enter">
                                        <Quote text />
                                    </div>
                                }
                            })
                    }}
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
                <div>
                    <p role="status" class="font-medium text-pretty">
                        {move || {
                            response
                                .get()
                                .map(|response| {
                                    view! {
                                        <span class="block animate-rise">{words(i18n, response)}</span>
                                    }
                                })
                        }}
                    </p>
                    <Show when=move || has_response.get()>
                        <div class="-ml-2.5">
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
