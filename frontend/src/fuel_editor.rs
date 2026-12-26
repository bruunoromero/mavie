//! Where the owner writes a note.

use crate::{
    app::Backend,
    components::{MainAction, QuietAction},
    fuel_drafts::Drafts,
    i18n::*,
    page_frame::PAGE_TITLE_ID,
    pages::Pages,
};
use leptos::{
    html,
    prelude::*,
    wasm_bindgen::JsCast,
    web_sys::{FocusOptions, HtmlElement, HtmlTextAreaElement},
};
use mavie_rules::{Action, Fuel, FuelRefusal, Page};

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
            // Once a screen shows it, the editor closes (`Root` in app.rs).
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

    let save_label = move || {
        if is_overtaken.get() {
            t_string!(i18n, fuel.save_anyway)
        } else {
            t_string!(i18n, fuel.save)
        }
    };
    let leads_to_list = move || is_overtaken.get() || refusal.get() == Some(FuelRefusal::Full);

    // Small enough to leave the buttons above the keyboard, also with something to say.
    view! {
        // The text is only set once: setting it again would disturb dictation.
        <textarea
            id="fuel"
            class="h-40 shrink-0 resize-none rounded-card border-2 border-line p-3.5 text-lead outline-none placeholder:text-ink/75 focus:border-action"
            aria-labelledby=PAGE_TITLE_ID
            node_ref=input
            placeholder=t_string!(i18n, fuel.placeholder)
            prop:value=text
            on:input=move |event| drafts.type_text(event_target_value(&event))
        ></textarea>
        <p role="status" class="text-small text-pretty not-empty:pt-2">
            {move || match refusal.get()? {
                FuelRefusal::Blank => None,
                FuelRefusal::TooLong => Some(t_string!(i18n, fuel.too_long)),
                FuelRefusal::Full => Some(t_string!(i18n, fuel.full)),
                FuelRefusal::Changed => Some(t_string!(i18n, fuel.changed)),
                FuelRefusal::Deleted => Some(t_string!(i18n, fuel.gone)),
            }}
        </p>
        <div class="-ml-2.5 mt-3 flex shrink-0 flex-wrap items-center justify-between gap-3">
            <QuietAction label=t_string!(i18n, fuel.cancel) disabled=busy on_tap=cancel />
            <div class="min-w-[min(--spacing(36),100%)]">
                <MainAction
                    label=Signal::derive(save_label)
                    disabled=Signal::derive(cannot_save)
                    on_tap=save
                />
            </div>
        </div>
        // The text stays, and so does the way back to it: writing or editing goes on with it.
        <Show when=leads_to_list>
            <QuietAction
                label=t_string!(i18n, fuel.title)
                on_tap=move |_| show_all()
            />
        </Show>
    }
}

/// iPhones only bring up the keyboard for a field that gets the focus during a tap, and the
/// editor isn't there yet. So a stand-in gets it first, and the editor takes it over.
fn call_keyboard() {
    let Ok(stand_in) = document().create_element("textarea") else {
        return;
    };
    stand_in.set_id(KEYBOARD_ID);
    // Not under 16px, or iPhones zoom in.
    stand_in.set_class_name("fixed top-0 text-body opacity-0");
    let stand_in: HtmlElement = stand_in.unchecked_into();
    if let Some(body) = document().body() {
        _ = body.append_child(&stand_in);
        focus(&stand_in);
    }
}

fn take_keyboard(input: &HtmlTextAreaElement) {
    focus(input);
    let end = input.value().encode_utf16().count() as u32;
    _ = input.set_selection_range(end, end);
    if let Some(stand_in) = document().get_element_by_id(KEYBOARD_ID) {
        stand_in.remove();
    }
}

/// The page may still be sliding into place, and scrolling to where the field is by now
/// would leave the page in the wrong one.
pub fn focus(field: &HtmlElement) {
    let options = FocusOptions::new();
    options.set_prevent_scroll(true);
    _ = field.focus_with_options(&options);
}
