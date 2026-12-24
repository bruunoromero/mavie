use crate::{app::Backend, fuel_drafts::Drafts, fuel_editor, i18n::*, pages::Pages};
use leptos::prelude::*;
use mavie_rules::{Action, Fuel, FuelEntry, Page, Screen};

/// All the owner's notes.
#[component]
pub fn FuelList(screen: Screen, backend: Backend, drafts: Drafts, pages: Pages) -> impl IntoView {
    let i18n = use_i18n();
    let asks_for_first = screen.asks_for_first_fuel();
    let entries = screen.fuel.into_iter().map(|entry| match entry {
        FuelEntry::Note { fuel, strong } => {
            view! { <Note fuel strong backend drafts pages /> }.into_any()
        }
        FuelEntry::Deleted(id) => view! {
            <li class="deleted">
                <span role="status">{t!(i18n, fuel.deleted)}</span>
                <button
                    class="quiet"
                    disabled=backend.busy
                    on:click=move |_| backend.act(Action::RestoreFuel(id))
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
fn Note(fuel: Fuel, strong: bool, backend: Backend, drafts: Drafts, pages: Pages) -> impl IntoView {
    let i18n = use_i18n();
    let busy = backend.busy;
    let id = fuel.id;
    let is_unfinished = drafts.unfinished(id).is_some();
    // Tells the buttons of one note from those of the next.
    let text_id = format!("fuel-{}", id.0);
    let text = fuel.text.clone();

    view! {
        <li class:strong=strong>
            <p id=text_id.clone()>{text}</p>
            <div class="choices">
                // The name stays the same: `aria-pressed` tells whether it is on. It isn't
                // really disabled while busy, or it would lose the focus with every change.
                <button
                    class="quiet mark"
                    aria-pressed=strong.to_string()
                    aria-describedby=text_id.clone()
                    aria-disabled=move || busy.get().to_string()
                    on:click=move |_| backend.act(Action::MarkFuel { id, strong: !strong })
                >
                    <span aria-hidden="true">{if strong { "★" } else { "☆" }}</span>
                    {t!(i18n, fuel.strong)}
                </button>
                <button
                    class="quiet"
                    aria-describedby=text_id.clone()
                    on:click=move |_| fuel_editor::edit(&fuel, drafts, pages)
                >
                    {if is_unfinished {
                        t_string!(i18n, fuel.continue_edit)
                    } else {
                        t_string!(i18n, fuel.edit)
                    }}
                </button>
                <button
                    class="quiet"
                    aria-describedby=text_id
                    disabled=busy
                    on:click=move |_| backend.act(Action::DeleteFuel(id))
                >
                    {t!(i18n, fuel.delete)}
                </button>
            </div>
        </li>
    }
}
