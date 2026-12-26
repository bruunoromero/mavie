//! Where the owner moves, in the settings.

use crate::{
    components::{SettingsGroup, SettingsSection, SettingsText},
    i18n::*,
    setting_fields::{Changes, SwitchField},
};
use leptos::prelude::*;
use mavie_rules::{MovementPlace, Setting};

/// A switch for each place.
#[component]
pub fn MovementPlacesSetting(changes: Changes) -> impl IntoView {
    let i18n = use_i18n();
    let switch = move |place| {
        let label = match place {
            MovementPlace::Gym => t_string!(i18n, movement_places.gym),
            MovementPlace::Treadmill => t_string!(i18n, movement_places.treadmill),
            MovementPlace::Home => t_string!(i18n, movement_places.home),
            MovementPlace::Outside => t_string!(i18n, movement_places.outside),
        };
        let saved = changes.saved(move |settings| settings.movement_places.has(place));
        let setting = move |is_on| Setting::MovementPlace { place, is_on };
        view! { <SwitchField label changes saved setting /> }
    };
    view! {
        <SettingsSection title=t_string!(i18n, movement_places.title)>
            <SettingsGroup>
                <SettingsText text=t_string!(i18n, movement_places.intro) />
                {MovementPlace::ALL.map(switch).collect_view()}
            </SettingsGroup>
        </SettingsSection>
    }
}
