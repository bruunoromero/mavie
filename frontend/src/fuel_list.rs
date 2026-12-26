//! All the owner's notes.

use crate::{
    app::Backend,
    components::{
        Dock, Icon, IconButton, MainAction, Message, QuietAction, SettingsGroup, SettingsSection,
    },
    flowers::Petals,
    fuel_drafts::Drafts,
    fuel_editor,
    i18n::*,
    motion::Pose,
    note_menu::{self, LIFTED, NoteMenu, NoteMenuView},
    pages::Pages,
    scene::Vignette,
    setting_fields::{Changes, PickField},
};
use leptos::prelude::*;
use mavie_rules::{Action, Fuel, FuelEntry, Screen, Setting, Sky};

#[component]
pub fn FuelList(
    #[prop(into)] sky: Signal<Sky>,
    backend: Backend,
    drafts: Drafts,
    pages: Pages,
) -> impl IntoView {
    let i18n = use_i18n();
    let screen = backend.screen;
    let menu = NoteMenu::new();
    let asks_for_first = Memo::new(move |_| {
        screen.with(|screen| screen.as_ref().is_some_and(Screen::asks_for_first_fuel))
    });
    let entries = move || {
        let entries = screen.with(|screen| screen.as_ref().map(|screen| screen.fuel.clone()));
        let entries = entries.unwrap_or_default().into_iter();
        entries
            .map(|entry| match entry {
                FuelEntry::Note { fuel, strong } => {
                    view! { <Note fuel strong backend menu /> }.into_any()
                }
                FuelEntry::Deleted(id) => view! {
                    <li class="flex items-center justify-between rounded-card bg-card py-1 pr-1.5 pl-4">
                        <span role="status">{t!(i18n, fuel.deleted)}</span>
                        <QuietAction
                            label=t_string!(i18n, fuel.restore)
                            disabled=backend.busy
                            on_tap=move |_| backend.act(Action::RestoreFuel(id))
                        />
                    </li>
                }
                .into_any(),
            })
            .collect_view()
    };

    view! {
        <Show
            when=move || asks_for_first.get()
            fallback=move || {
                view! {
                    <ul
                        role="list"
                        class="grid shrink-0 gap-3 pb-4"
                        on:touchmove=move |event| menu.hold.keep_still(&event)
                        on:touchend=move |event| menu.hold.end_touch(&event)
                    >
                        {entries}
                    </ul>
                }
            }
        >
            <Vignette sky pose=Pose::Waving />
            <Message title=t_string!(i18n, fuel.first) lead=t_string!(i18n, fuel.first_lead).into_any() />
        </Show>
        <Dock>
            <NoteMenuView menu backend drafts pages />
            <MainAction
                label=t_string!(i18n, fuel.write)
                on_tap=move |_| fuel_editor::write_new(drafts, pages)
            />
        </Dock>
    }
}

/// A strong note stands out by its colour and its flower alone: a larger text would move the
/// buttons under the finger that marks it.
#[component]
fn Note(fuel: Fuel, strong: bool, backend: Backend, menu: NoteMenu) -> impl IntoView {
    let i18n = use_i18n();
    let busy = backend.busy;
    let Fuel { id, text } = fuel;
    // Tells the buttons of one note from those of the next.
    let text_id = format!("fuel-{}", id.0);
    let colors = if strong {
        "bg-action text-on-action"
    } else {
        "bg-card"
    };

    view! {
        <li
            id=note_menu::card_id(id)
            class=move || {
                // So late that a tap or a scroll lifts nothing.
                let is_held = menu.hold.may_be_on(id);
                let slowly = if is_held { "delay-150 duration-slide" } else { "" };
                let lifted = if is_held { LIFTED } else { "" };
                // Its picture lies above the rest then.
                let unseen = if menu.is_open(id) { "opacity-0" } else { "" };
                format!(
                    "rounded-card px-4 pt-3.5 pb-1 transition-[color,background-color,scale] {colors} {slowly} {lifted} {unseen}",
                )
            }
            on:pointerdown=move |event| menu.press(&event, id)
            on:contextmenu=move |event| menu.ask(&event, id)
        >
            // As the owner wrote it, but never wider than the screen.
            <p id=text_id.clone() class="wrap-anywhere whitespace-pre-wrap">
                {text}
            </p>
            <div class="mt-1 -mr-3.5 -ml-2.5 flex flex-wrap items-center justify-between">
                // The name stays the same: `aria-pressed` tells whether it is on. It isn't
                // really disabled while busy, or it would lose the focus with every change.
                <QuietAction
                    attr:aria-pressed=strong.to_string()
                    attr:aria-describedby=text_id.clone()
                    attr:aria-disabled=move || busy.get().to_string()
                    label=t_string!(i18n, fuel.strong)
                    on_tap=move |_| backend.act(Action::MarkFuel { id, strong: !strong })
                >
                    <StrongMark strong />
                </QuietAction>
                <IconButton
                    attr:id=note_menu::button_id(id)
                    attr:aria-describedby=text_id
                    attr:aria-haspopup="menu"
                    attr:aria-expanded=move || menu.is_open(id).to_string()
                    icon=Icon::More
                    label=t_string!(i18n, fuel.menu)
                    on_tap=move |_| menu.open(id)
                />
            </div>
        </li>
    }
}

/// A flower in bloom, or only its outline.
#[component]
fn StrongMark(strong: bool) -> impl IntoView {
    let (petals, middle) = if strong {
        ("fill-mavie-body", "fill-action-edge")
    } else {
        ("fill-none stroke-current stroke-2", "fill-current")
    };
    view! {
        <svg class="size-6" viewBox="-17 -20 34 36" aria-hidden="true">
            <g class=petals>
                <Petals />
            </g>
            <circle class=middle r="6" />
        </svg>
    }
}

/// How often the Nudges for Movement carry one.
#[component]
pub fn NotesInNudgesSetting(changes: Changes) -> impl IntoView {
    let i18n = use_i18n();
    let choices = [
        (false, t_string!(i18n, fuel.every_second_nudge).to_owned()),
        (true, t_string!(i18n, fuel.every_nudge).to_owned()),
    ];
    view! {
        <SettingsSection title=t_string!(i18n, fuel.title)>
            <SettingsGroup>
                <PickField
                    label=t_string!(i18n, fuel.in_nudges)
                    changes
                    saved=changes.saved(|settings| settings.note_in_every_nudge)
                    choices=choices.into()
                    setting=Setting::NoteInEveryNudge
                />
            </SettingsGroup>
        </SettingsSection>
    }
}
