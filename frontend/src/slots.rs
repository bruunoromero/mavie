//! The Movement Slots that the owner can pick with one tap.

use crate::{
    components::{Choice, Choices},
    i18n::*,
};
use jiff::civil::Time;
use leptos::prelude::*;
use mavie_rules::{MovementSlot, SlotTimes};

#[component]
pub fn Slots(
    slots: Vec<MovementSlot>,
    times: SlotTimes,
    /// The one that stands already, if the owner is changing it.
    current: Option<MovementSlot>,
    #[prop(into)] disabled: Signal<bool>,
    #[prop(into)] on_pick: Callback<MovementSlot>,
) -> impl IntoView {
    let i18n = use_i18n();
    let choice = move |slot: MovementSlot| {
        let name = match slot {
            MovementSlot::BeforeWork => t_string!(i18n, question.before_work),
            MovementSlot::Lunch => t_string!(i18n, question.lunch),
            MovementSlot::AfterWork => t_string!(i18n, question.after_work),
        };
        let is_current = current == Some(slot);
        view! { <Choice is_current label=clock_time(times.of(slot)) detail=name disabled on_tap=move |_| on_pick.run(slot) /> }
    };
    view! { <Choices>{slots.into_iter().map(choice).collect_view()}</Choices> }
}

/// A time as the owner reads it.
pub fn clock_time(time: Time) -> String {
    time.strftime("%H:%M").to_string()
}
