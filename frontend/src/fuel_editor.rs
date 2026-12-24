//! Where the owner writes a note.

use crate::{app::Backend, fuel_drafts::Drafts, i18n::*, pages::Pages};
use leptos::{
    html,
    prelude::*,
    wasm_bindgen::JsCast,
    web_sys::{HtmlElement, HtmlTextAreaElement},
};
use mavie_rules::{Action, Fuel, FuelDraft, FuelRefusal, Page};

const KEYBOARD_ID: &str = "keyboard";

/// Opens a new note, ready to type. Call it straight from a tap.
pub fn write_new(drafts: Drafts, pages: Pages) {
    call_keyboard();
    drafts.write_new();
    pages.open(Page::WriteFuel);
}

/// Opens a saved note, ready to type. Call it straight from a tap.
pub fn edit(fuel: &Fuel, drafts: Drafts, pages: Pages) {
    call_keyboard();
    drafts.edit(fuel);
    pages.open(Page::WriteFuel);
}

/// The text is not tied to anything the backend says, so the editor stays, with its cursor,
/// while the screen is loaded again.
#[component]
pub fn FuelEditor(drafts: Drafts, backend: Backend, pages: Pages) -> impl IntoView {
    let i18n = use_i18n();
    let Backend { screen, busy, .. } = backend;
    if untrack(|| drafts.open()).is_none() {
        drafts.write_new();
    }
    let opened = untrack(|| drafts.open());
    let is_new = opened.as_ref().is_none_or(FuelDraft::is_new);
    let text = opened.map(|draft| draft.text).unwrap_or_default();

    let input = NodeRef::<html::Textarea>::new();
    Effect::new(move |_| {
        if let Some(input) = input.get() {
            take_keyboard(&input);
        }
    });

    let refusal = Memo::new(move |_| {
        let draft = drafts.open()?;
        screen.with(|screen| screen.as_ref()?.fuel_refusal(&draft))
    });
    // The owner can save anyway, now that they know.
    let is_overtaken = Memo::new(move |_| {
        matches!(
            refusal.get(),
            Some(FuelRefusal::Changed | FuelRefusal::Deleted)
        )
    });
    let cannot_save = move || {
        let is_refused = refusal.get().is_some() && !is_overtaken.get();
        busy.get() || is_refused || screen.with(Option::is_none)
    };
    let show_all = move || pages.replace(Page::Fuel);
    let save = move |_| {
        if is_overtaken.get_untracked() {
            drafts.overrule();
        }
        match drafts.send() {
            // Once a screen shows it, the editor closes (`Home` in app.rs).
            Some(draft) => backend.act(Action::WriteFuel(draft)),
            None => show_all(),
        }
    };
    let cancel = move |_| {
        let is_changed = untrack(|| drafts.open()).is_some_and(|draft| draft.is_changed());
        let question = t_string!(i18n, fuel.discard);
        if !is_changed || window().confirm_with_message(question).unwrap_or(false) {
            drafts.discard();
            show_all();
        }
    };

    view! {
        <section class="editor">
            <h2>
                <label for="fuel">
                    {if is_new {
                        t_string!(i18n, fuel.new_title)
                    } else {
                        t_string!(i18n, fuel.edit_title)
                    }}
                </label>
            </h2>
            // The text is only set once: setting it again would disturb dictation.
            <textarea
                id="fuel"
                node_ref=input
                placeholder=t_string!(i18n, fuel.placeholder)
                prop:value=text
                on:input=move |event| drafts.type_text(event_target_value(&event))
            ></textarea>
            <p role="status">
                {move || match refusal.get()? {
                    FuelRefusal::Blank => None,
                    FuelRefusal::TooLong => Some(t_string!(i18n, fuel.too_long)),
                    FuelRefusal::Full => Some(t_string!(i18n, fuel.full)),
                    FuelRefusal::Changed => Some(t_string!(i18n, fuel.changed)),
                    FuelRefusal::Deleted => Some(t_string!(i18n, fuel.gone)),
                }}
            </p>
            <div class="choices">
                <button class="quiet" disabled=busy on:click=cancel>
                    {t!(i18n, fuel.cancel)}
                </button>
                <button disabled=cannot_save on:click=save>
                    {move || {
                        if is_overtaken.get() {
                            t_string!(i18n, fuel.save_anyway)
                        } else {
                            t_string!(i18n, fuel.save)
                        }
                    }}
                </button>
            </div>
            // The text stays: the list leads back here.
            <Show when=move || is_overtaken.get() || refusal.get() == Some(FuelRefusal::Full)>
                <button class="quiet" on:click=move |_| pages.open(Page::Fuel)>
                    {t!(i18n, fuel.title)}
                </button>
            </Show>
        </section>
    }
}

/// iPhones only bring up the keyboard for a field that gets the focus during a tap, and the
/// editor isn't there yet. So a stand-in gets it first, and the editor takes it over.
fn call_keyboard() {
    let Ok(stand_in) = document().create_element("textarea") else {
        return;
    };
    stand_in.set_id(KEYBOARD_ID);
    let stand_in: HtmlElement = stand_in.unchecked_into();
    if let Some(body) = document().body() {
        _ = body.append_child(&stand_in);
        _ = stand_in.focus();
    }
}

fn take_keyboard(input: &HtmlTextAreaElement) {
    _ = input.focus();
    let end = input.value().encode_utf16().count() as u32;
    _ = input.set_selection_range(end, end);
    if let Some(stand_in) = document().get_element_by_id(KEYBOARD_ID) {
        stand_in.remove();
    }
}
