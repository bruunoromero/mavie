//! Where the owner writes a note.

use crate::{
    app::Backend,
    components::{Icon, IconButton, MainAction, QuietAction},
    confirmation::{Confirmation, ConfirmationButton},
    fuel_drafts::Drafts,
    i18n::*,
    input::TEXT_FIELDS,
    page_frame::{PAGE_TITLE_ID, PageBody, PageHeader},
    page_gestures::PageGestures,
    pages::Pages,
    problem::ProblemCard,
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
pub fn FuelEditor(
    title: Signal<String>,
    is_covered: Memo<bool>,
    has_screen: Memo<bool>,
    retry: Callback<()>,
    #[prop(into)] trouble: ViewFn,
    drafts: Drafts,
    backend: Backend,
    pages: Pages,
) -> impl IntoView {
    let i18n = use_i18n();
    let gestures = expect_context::<PageGestures>();
    let Backend {
        screen,
        problem,
        busy,
        ..
    } = backend;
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

    let confirm_discard = RwSignal::new(false);
    let cancel_button = NodeRef::<html::Button>::new();
    Effect::new(move |_| {
        if is_covered.get() {
            confirm_discard.set(false);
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
    let cannot_save = move || busy.get() || refusal.get().is_some() || screen.with(Option::is_none);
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
        if is_changed {
            confirm_discard.set(true);
        } else {
            drafts.discard();
            show_all();
        }
    };
    let discard = move |_| {
        confirm_discard.set(false);
        drafts.discard();
        show_all();
    };
    let keep_draft = move |_| {
        confirm_discard.set(false);
        show_all();
    };
    let keep_editing = Callback::new(move |()| {
        confirm_discard.set(false);
        if let Some(input) = input.get_untracked() {
            focus(&input);
        }
    });

    let save_class = move || {
        if busy.get() {
            "pressable glass min-h-11.5 shrink-0 rounded-full px-3.5 font-semibold text-tint"
        } else {
            "glass min-h-11.5 shrink-0 rounded-full px-3.5 font-semibold text-tint transition duration-press active:opacity-60 disabled:opacity-60"
        }
    };

    view! {
        // Large text leaves no room for the title between the buttons, so it goes below them.
        <PageHeader class="flex items-center justify-between gap-2 px-5 @max-[19rem]:flex-wrap @max-[19rem]:px-4">
            <button
                node_ref=cancel_button
                class="pressable glass min-h-11.5 shrink-0 rounded-full px-3.5 font-medium"
                disabled=busy
                on:click=cancel
            >
                {t_string!(i18n, fuel.cancel)}
            </button>
            <h1
                id=move || (!is_covered.get()).then_some(PAGE_TITLE_ID)
                class="min-w-0 flex-1 text-center text-lead font-semibold wrap-anywhere hyphens-auto @max-[19rem]:order-last @max-[19rem]:basis-full"
            >
                {title}
            </h1>
            // Prevent mousedown from stealing focus from `#fuel` when a save fails.
            <button
                class=save_class
                disabled=Signal::derive(cannot_save)
                on:mousedown=move |event| event.prevent_default()
                on:click=save
            >
                {t_string!(i18n, fuel.save)}
            </button>
            // What pulling the page down does, for VoiceOver and the keyboard. With large text
            // there is only room below the bar, where it moves nothing.
            <IconButton
                attr:data-unseen="true"
                class="glass not-focus-visible:sr-only @max-[19rem]:absolute @max-[19rem]:top-full @max-[19rem]:right-4"
                icon=Icon::Close
                label=t_string!(i18n, close)
                on_tap=move |_| gestures.close_all()
            />
        </PageHeader>
        <ProblemCard problem busy retry />
        <PageBody is_covered has_screen to_top=None>
            {move || trouble.run()}
            // Tall enough to breathe now that Cancel/Save live in the header, while keeping
            // refusal text and errors above the iPhone keyboard (~480px).
            <textarea
                id="fuel"
                class="h-56 shrink-0 resize-none rounded-card border-2 border-line p-3.5 text-lead outline-none placeholder:text-ink/75 focus:border-tint"
                aria-labelledby=PAGE_TITLE_ID
                node_ref=input
                placeholder=t_string!(i18n, fuel.placeholder)
                prop:value=text
                on:input=move |event| drafts.type_text(event_target_value(&event))
            ></textarea>
            <p role="status" class="shrink-0 text-small text-pretty not-empty:pt-2">
                {move || match refusal.get()? {
                    FuelRefusal::Blank => None,
                    FuelRefusal::TooLong => Some(t_string!(i18n, fuel.too_long)),
                    FuelRefusal::Full => Some(t_string!(i18n, fuel.full)),
                    FuelRefusal::Changed => Some(t_string!(i18n, fuel.changed)),
                    FuelRefusal::Deleted => Some(t_string!(i18n, fuel.gone)),
                }}
            </p>
            // The text stays, and so does the way back to it: writing or editing goes on with it.
            <Show when=move || is_overtaken.get()>
                <div class="mt-3 shrink-0 grid gap-2">
                    <MainAction
                        label=t_string!(i18n, fuel.save_anyway)
                        disabled=busy
                        on_tap=save
                    />
                    <div class="-ml-2.5 self-start">
                        <QuietAction
                            label=t_string!(i18n, fuel.title)
                            on_tap=move |_| show_all()
                        />
                    </div>
                </div>
            </Show>
            <Show when=move || refusal.get() == Some(FuelRefusal::Full)>
                <div class="mt-2 -ml-2.5 shrink-0 self-start">
                    <QuietAction
                        label=t_string!(i18n, fuel.title)
                        on_tap=move |_| show_all()
                    />
                </div>
            </Show>
        </PageBody>
        <Confirmation
            open=confirm_discard
            source=cancel_button
            title=t_string!(i18n, fuel.discard)
            go_on_label=t_string!(i18n, fuel.keep_editing)
            on_go_on=keep_editing
        >
            <ConfirmationButton
                label=t_string!(i18n, fuel.discard_action)
                is_destructive=true
                on_tap=discard
            />
            <ConfirmationButton
                label=t_string!(i18n, fuel.keep_draft)
                on_tap=keep_draft
            />
        </Confirmation>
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

/// For a frame after a tap, which may come late: by then the owner may be in a field already, and
/// what they type would go nowhere.
pub fn focus_unless_typing(button: &HtmlElement) {
    let active = document().active_element();
    if !active.is_some_and(|it| it.matches(TEXT_FIELDS).unwrap_or(false)) {
        focus(button);
    }
}
