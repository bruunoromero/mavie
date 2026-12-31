//! Where a Routine is done, which the owner chooses while they pick its exercises, or later on its
//! page.

use crate::{components::SegmentedControl, i18n::*};
use leptos::prelude::*;
use mavie_rules::MovementPlace;

#[component]
pub fn PlaceControl(
    #[prop(into)] place: Signal<MovementPlace>,
    on_choose: impl Fn(MovementPlace) + Copy + 'static,
) -> impl IntoView {
    let i18n = use_i18n();
    let choices = MovementPlace::ALL.map(|place| {
        let label = match place {
            MovementPlace::Gym => t_string!(i18n, movement_place.gym),
            MovementPlace::Home => t_string!(i18n, movement_place.home),
            MovementPlace::Outside => t_string!(i18n, movement_place.outside),
        };
        (place, label)
    });
    let label = t_string!(i18n, movement_place.title);
    view! { <SegmentedControl label choices chosen=place on_choose /> }
}
