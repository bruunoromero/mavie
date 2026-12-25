//! The patterns that every screen is made of. DESIGN.md says when to use which.

use crate::{i18n::*, page_gestures::PageGestures, pages::Pages};
use leptos::{ev::MouseEvent, html, prelude::*};
use mavie_rules::Page;

/// Keeps the iPhone's clock and battery, which are white, readable over any page. Takes no
/// room where the page doesn't reach behind them.
#[component]
pub fn StatusBar() -> impl IntoView {
    view! {
        <div class="pointer-events-none fixed inset-x-0 top-0 z-10 h-[calc(1.5*env(safe-area-inset-top))] bg-linear-to-b from-status-bar from-25% to-transparent"></div>
    }
}

/// Lies over the lower edge of the scene, with what there is to say and do. Never lower than
/// with one action and the home's foot, so that the picture stays in place while the screen
/// loads. What comes into it rises.
#[component]
pub fn Sheet(children: Children) -> impl IntoView {
    view! {
        <div class="relative -mt-7 min-h-67 rounded-t-sheet bg-sheet px-5 pt-5.5 pb-[max(--spacing(5),env(safe-area-inset-bottom))] *:animate-rise">
            {children()}
        </div>
    }
}

/// Slides up over the hill, whose sky stays visible above it, and down again when it is pulled or
/// closed. It stays in place when one page follows another, so that an editor opened from a page
/// never moves under the keyboard. Inside go a [`PageBody`] and what must stay in view above it.
/// What takes a finger for itself there tells the [`PageGestures`], which are in the context.
#[component]
pub fn PageFrame(
    #[prop(into)] title: Signal<&'static str>,
    close_label: &'static str,
    pages: Pages,
    children: Children,
) -> impl IntoView {
    let page = NodeRef::new();
    let gestures = PageGestures::new(page, pages);
    provide_context(gestures);
    view! {
        <main
            node_ref=page
            class="fixed z-10 inset-x-0 top-[max(--spacing(13.5),calc(env(safe-area-inset-top)+--spacing(4)))] bottom-0 mx-auto flex max-w-app animate-slide-up flex-col rounded-t-sheet bg-sheet shadow-page"
            on:touchstart=move |event| gestures.began(&event)
            on:touchmove=move |event| gestures.moved(&event)
            on:touchend=move |event| gestures.ended(&event)
            on:touchcancel=move |_| gestures.give_up()
        >
            // It never scrolls, so no finger on it is the browser's. Its padding lines up the
            // drawing of the icon with the content, not the room to tap.
            <header class="flex shrink-0 touch-none items-center justify-between gap-2 pt-3.5 pr-1.25 pb-1.5 pl-5">
                <h1 id=PAGE_TITLE_ID class="min-w-0 text-title wrap-anywhere hyphens-auto">
                    {title}
                </h1>
                <IconButton icon=Icon::Close label=close_label on_tap=move |_| gestures.close() />
            </header>
            {children()}
        </main>
    }
}

/// For a field that the title of its page already names.
pub const PAGE_TITLE_ID: &str = "page-title";

/// The part of a page that scrolls. It starts at the top each time another `page` is in it.
#[component]
pub fn PageBody(#[prop(into)] page: Signal<Page>, children: Children) -> impl IntoView {
    let body = NodeRef::<html::Div>::new();
    Effect::new(move |_| {
        page.track();
        if let Some(body) = body.get() {
            body.set_scroll_top(0);
        }
    });
    view! {
        <div node_ref=body class="flex min-h-0 grow flex-col overflow-y-auto overscroll-contain px-5 pt-2 pb-[max(--spacing(6),env(safe-area-inset-bottom))] has-[[data-dock]]:pb-0">
            {children()}
        </div>
    }
}

/// Keeps the main action of a page in view: the last thing in a [`PageBody`].
#[component]
pub fn Dock(children: Children) -> impl IntoView {
    view! {
        <div
            data-dock
            class="sticky bottom-0 -mx-5 mt-auto shrink-0 border-t border-line bg-sheet px-5 pt-2.5 pb-[max(--spacing(4),env(safe-area-inset-bottom))]"
        >
            {children()}
        </div>
    }
}

/// What the screen says, and below it what the owner can do.
#[component]
pub fn Message(
    title: impl IntoView + 'static,
    /// The owner's words, if the screen is about them. They come before the lead.
    #[prop(optional_no_strip)]
    quote: Option<String>,
    #[prop(optional_no_strip, into)] lead: Option<AnyView>,
    /// Whether VoiceOver says it at once, because something went wrong.
    #[prop(optional)]
    is_alert: bool,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
        <div class="grid gap-3">
            <div role=is_alert.then_some("alert")>
                <h1 class="text-title text-balance wrap-anywhere hyphens-auto">{title}</h1>
                {quote
                    .map(|text| {
                        view! {
                            <div class="mb-2.5">
                                <Quote text is_lead=true />
                            </div>
                        }
                    })}
                {lead
                    .map(|lead| {
                        view! { <p class="mt-1.25 text-lead text-pretty opacity-85">{lead}</p> }
                    })}
            </div>
            {children.map(|children| children())}
        </div>
    }
}

/// The owner's words, where they come up by themselves. A very long note is shortened here,
/// so that it fits next to everything else, but never in the list of notes.
#[component]
pub fn Quote(
    text: String,
    /// Whether the screen is about them, and they don't only support an action.
    #[prop(optional)]
    is_lead: bool,
) -> impl IntoView {
    let i18n = use_i18n();
    view! {
        <p class=if is_lead {
            "mt-3.5 line-clamp-8 wrap-anywhere text-fuel text-pretty"
        } else {
            "line-clamp-6 wrap-anywhere text-pretty"
        }>
            {t!(i18n, fuel.quote, text)}
        </p>
    }
}

/// Something that matters whatever the owner came for: a few words, then what they can do. It
/// lies over the scene, or above the content of a page, and never replaces either.
#[component]
pub fn Banner(children: Children) -> impl IntoView {
    view! {
        <section class="flex flex-wrap items-center gap-x-3 gap-y-2 rounded-card border border-line bg-sheet py-3 pr-3 pl-4">
            {children()}
        </section>
    }
}

/// What a [`Banner`] is there for. The main action of the screen stays the only loud one.
#[component]
pub fn BannerAction(
    label: &'static str,
    #[prop(optional, into)] disabled: Signal<bool>,
    on_tap: impl FnMut(MouseEvent) + 'static,
) -> impl IntoView {
    view! {
        <button
            class="pressable min-h-11 min-w-0 rounded-card bg-card px-4 py-1.5 font-semibold wrap-anywhere hyphens-auto"
            disabled=disabled
            on:click=on_tap
        >
            {label}
        </button>
    }
}

const MAIN_ACTION: &str = "mb-1.25 grid min-h-15.5 w-full place-items-center rounded-action bg-action px-4.5 py-2 text-center text-button text-on-action shadow-action transition duration-press active:translate-y-1.25 active:shadow-none disabled:opacity-60 disabled:delay-300";

/// The one thing a screen is for. At most one per screen.
#[component]
pub fn MainAction(
    #[prop(into)] label: Signal<&'static str>,
    #[prop(optional, into)] disabled: Signal<bool>,
    on_tap: impl FnMut(MouseEvent) + 'static,
) -> impl IntoView {
    view! {
        <button
            class=MAIN_ACTION
            disabled=disabled
            on:click=on_tap
        >
            {label}
        </button>
    }
}

/// A [`MainAction`] that leaves the app for another address.
#[component]
pub fn MainLink(label: &'static str, href: &'static str) -> impl IntoView {
    view! {
        <a class=MAIN_ACTION href=href>
            {label}
        </a>
    }
}

/// Answers of equal weight to what the screen asks, side by side for as long as they fit.
/// Inside go a few [`Choice`]s. For longer ones there is [`ChoiceList`].
#[component]
pub fn Choices(children: Children) -> impl IntoView {
    view! { <div class="flex flex-wrap gap-2.5">{children()}</div> }
}

/// Answers of equal weight that need a line each, one below the other.
#[component]
pub fn ChoiceList(children: Children) -> impl IntoView {
    view! { <div class="grid gap-2.5">{children()}</div> }
}

/// One of the answers. None of them is the loud one.
#[component]
pub fn Choice(
    #[prop(into)] label: String,
    /// What it means, or what follows.
    detail: impl IntoView + 'static,
    #[prop(into)] disabled: Signal<bool>,
    on_tap: impl FnMut(MouseEvent) + 'static,
) -> impl IntoView {
    view! {
        <button
            class="pressable min-h-14.5 min-w-0 grow basis-20 rounded-action bg-card px-3.5 py-2 text-center text-lead font-medium wrap-anywhere"
            disabled=disabled
            on:click=on_tap
        >
            <span class="block text-button">{label}</span>
            " "
            {detail}
        </button>
    }
}

/// The way out, or back. Always there, never loud. Also what can be done with one of many
/// things. A drawing can go inside, before the label.
#[component]
pub fn QuietAction(
    label: &'static str,
    #[prop(optional, into)] disabled: Signal<bool>,
    on_tap: impl FnMut(MouseEvent) + 'static,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
        <button
            class="pressable inline-flex min-h-11 items-center justify-center gap-1.5 rounded-action px-2.5 font-medium"
            disabled=disabled
            on:click=on_tap
        >
            {children.map(|children| children())}
            {label}
        </button>
    }
}

/// Two [`QuietAction`]s of equal weight: outlined halves, as wide as what is above them. Once
/// one label is too long for its half, they stand one below the other.
#[component]
pub fn ActionPair(children: Children) -> impl IntoView {
    view! {
        // A hair less than half each, so that rounding never parts them.
        <div class="flex flex-wrap gap-2.5 *:min-h-12.5 *:min-w-max *:grow *:basis-[calc(50%_-_--spacing(1.5))] *:border-2 *:border-line *:px-1">
            {children()}
        </div>
    }
}

/// One subject on the page of settings: a heading, then its [`SettingsGroup`]s.
#[component]
pub fn SettingsSection(title: &'static str, children: Children) -> impl IntoView {
    view! {
        <section class="grid grid-cols-1 gap-3">
            <h2 class="mt-2 text-lead font-semibold">{title}</h2>
            {children()}
        </section>
    }
}

/// Rows that belong together, with a line between them. A row can also be a [`SettingsText`]
/// or anything else that brings its own height.
#[component]
pub fn SettingsGroup(children: Children) -> impl IntoView {
    view! { <div class="divide-y divide-line rounded-card bg-card px-4 py-1">{children()}</div> }
}

/// What is set, and to what. Nothing to tap.
#[component]
pub fn SettingsRow(label: &'static str, children: Children) -> impl IntoView {
    view! {
        <p class="flex min-h-14 flex-wrap items-center justify-between gap-x-3 py-2">
            <span class="wrap-anywhere">{label}</span>
            <span class="wrap-anywhere opacity-80">{children()}</span>
        </p>
    }
}

/// Explains the rows around it.
#[component]
pub fn SettingsText(text: impl IntoView + 'static) -> impl IntoView {
    view! { <p class="py-3.5 text-pretty">{text}</p> }
}

/// A row that does something when tapped. What it changes can go inside, after the label.
#[component]
pub fn SettingsAction(
    label: impl IntoView + 'static,
    #[prop(optional, into)] disabled: Signal<bool>,
    on_tap: impl FnMut(MouseEvent) + 'static,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
        <button
            class="pressable flex min-h-14 w-full flex-wrap items-center justify-between gap-x-3 py-2 text-left font-medium"
            disabled=disabled
            on:click=on_tap
        >
            <span class="wrap-anywhere">{label}</span>
            {children
                .map(|children| {
                    view! { " " <span class="wrap-anywhere opacity-80">{children()}</span> }
                })}
        </button>
    }
}

/// A small drawing on a square of 24, in the colour of the text around it.
#[derive(Clone, Copy)]
pub enum Icon {
    Notes,
    Settings,
    Close,
    /// What else can be done, such as with a note.
    More,
}

/// `label` is only heard, by VoiceOver.
#[component]
pub fn IconButton(
    icon: Icon,
    label: &'static str,
    on_tap: impl FnMut(MouseEvent) + 'static,
) -> impl IntoView {
    let lines = match icon {
        Icon::Notes => "M5 4h14v11l-5 5H5zM14 20v-5h5M9 9h6M9 13h3",
        Icon::Settings => {
            "M4 8h8.4M17.6 8H20M4 16h2.4M11.6 16H20\
             M12.4 8a2.6 2.6 0 1 0 5.2 0a2.6 2.6 0 1 0 -5.2 0\
             M6.4 16a2.6 2.6 0 1 0 5.2 0a2.6 2.6 0 1 0 -5.2 0"
        }
        Icon::Close => "M6 6l12 12M18 6L6 18",
        Icon::More => {
            "M4.5 12a.5 .5 0 1 0 1 0a.5 .5 0 1 0 -1 0\
             M11.5 12a.5 .5 0 1 0 1 0a.5 .5 0 1 0 -1 0\
             M18.5 12a.5 .5 0 1 0 1 0a.5 .5 0 1 0 -1 0"
        }
    };
    view! {
        <button
            class="pressable grid size-11.5 shrink-0 place-items-center rounded-full"
            aria-label=label
            on:click=on_tap
        >
            <svg
                class="size-6.5 fill-none stroke-current"
                viewBox="0 0 24 24"
                stroke-width="2"
                stroke-linecap="round"
                stroke-linejoin="round"
                aria-hidden="true"
            >
                <path d=lines />
            </svg>
        </button>
    }
}
