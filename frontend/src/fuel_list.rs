use crate::{fuel_drafts::Drafts, fuel_editor, i18n::*, pages::Pages};
use leptos::prelude::*;
use mavie_rules::{Action, Fuel, FuelEntry, Page, Screen};

/// All the owner's notes.
#[component]
pub fn FuelList(
    screen: Screen,
    #[prop(into)] busy: Signal<bool>,
    drafts: Drafts,
    pages: Pages,
    act: impl Fn(Action) + Copy + Send + 'static,
) -> impl IntoView {
    let i18n = use_i18n();
    let asks_for_first = screen.asks_for_first_fuel();
    let entries = screen.fuel.into_iter().map(|entry| match entry {
        FuelEntry::Note(fuel) => view! { <Note fuel busy drafts pages act /> }.into_any(),
        FuelEntry::Deleted(id) => view! {
            <li class="deleted">
                <span role="status">{t!(i18n, fuel.deleted)}</span>
                <button
                    class="quiet"
                    disabled=busy
                    on:click=move |_| act(Action::RestoreFuel(id))
                >
                    {t!(i18n, fuel.restore)}
                </button>
            </li>
        }
        .into_any(),
    });
    let entries = entries.collect_view();

    view! {
        <h2>{t!(i18n, fuel.title)}</h2>
        <Show when=move || asks_for_first>
            <p>{t!(i18n, fuel.first)}</p>
        </Show>
        <button on:click=move |_| fuel_editor::write_new(drafts, pages)>
            {t!(i18n, fuel.write)}
        </button>
        <ul class="fuel">{entries}</ul>
        <button class="quiet" on:click=move |_| pages.open(Page::Home)>
            {t!(i18n, fuel.back)}
        </button>
    }
}

#[component]
fn Note(
    fuel: Fuel,
    busy: Signal<bool>,
    drafts: Drafts,
    pages: Pages,
    act: impl Fn(Action) + Copy + Send + 'static,
) -> impl IntoView {
    let i18n = use_i18n();
    let id = fuel.id;
    // Tells the buttons of one note from those of the next.
    let text_id = format!("fuel-{}", id.0);
    let text = fuel.text.clone();

    view! {
        <li>
            <p id=text_id.clone()>{text}</p>
            <div class="choices">
                <button
                    class="quiet"
                    aria-describedby=text_id.clone()
                    on:click=move |_| fuel_editor::edit(&fuel, drafts, pages)
                >
                    {t!(i18n, fuel.edit)}
                </button>
                <button
                    class="quiet"
                    aria-describedby=text_id
                    disabled=busy
                    on:click=move |_| act(Action::DeleteFuel(id))
                >
                    {t!(i18n, fuel.delete)}
                </button>
            </div>
        </li>
    }
}
