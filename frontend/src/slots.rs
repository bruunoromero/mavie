//! The Movement Slots that the owner can pick with one tap.

use crate::{
    components::{Choice, Choices},
    i18n::*,
};
use jiff::civil::Time;
use leptos::prelude::*;
use mavie_rules::MovementSlot;

#[component]
pub fn Slots(
    slots: Vec<MovementSlot>,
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
        view! { <Choice label=start(slot) detail=name disabled on_tap=move |_| on_pick.run(slot) /> }
    };
    view! { <Choices>{slots.into_iter().map(choice).collect_view()}</Choices> }
}

/// When a slot starts, as the owner reads it.
pub fn start(slot: MovementSlot) -> String {
    clock_time(slot.starts())
}

pub fn clock_time(time: Time) -> String {
    time.strftime("%H:%M").to_string()
}
