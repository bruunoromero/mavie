//! The patterns that every screen is made of. docs/patterns.md says when to use which.

use crate::i18n::*;
use leptos::{ev::MouseEvent, html, prelude::*};

/// Keeps the main action of a page in view: the last thing in a
/// [`PageBody`](crate::page_frame::PageBody).
#[component]
pub fn Dock(children: Children) -> impl IntoView {
    view! {
        <div
            data-dock
            class="sticky bottom-0 -mx-5 mt-auto shrink-0 px-5 pt-2.5 before:pointer-events-none before:absolute before:inset-x-0 before:-top-4 before:bottom-0 before:-z-10 before:bg-linear-to-t before:from-sheet before:from-70% before:to-transparent pb-[max(--spacing(4),env(safe-area-inset-bottom))]"
        >
            {children()}
        </div>
    }
}

/// What the screen says, and below it what the owner can do.
#[component]
pub fn Message(
    title: impl IntoView + 'static,
    /// A compact header control beside the title, such as a close button on a detour or the
    /// undo pill after a check-in.
    #[prop(optional_no_strip, into)]
    trailing: Option<AnyView>,
    /// The owner's words, if the screen is about them. They come before the lead.
    #[prop(optional_no_strip)]
    quote: Option<String>,
    #[prop(optional_no_strip, into)] lead: Option<AnyView>,
    /// Whether VoiceOver says it at once, because something went wrong.
    #[prop(optional)]
    is_alert: bool,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let header = match trailing {
        Some(trailing) => view! {
            // A long word in the control goes below a large title instead of crushing it.
            <div class="flex flex-wrap items-start gap-2.5">
                <h1
                    role=is_alert.then_some("alert")
                    class="min-w-0 grow basis-28 text-title text-balance wrap-anywhere hyphens-auto"
                >
                    {title}
                </h1>
                {trailing}
            </div>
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
                    view! { <p class="mt-1.25 text-lead text-pretty wrap-anywhere opacity-85">{lead}</p> }
                })}
        }
        .into_any(),
        None => view! {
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
                        view! { <p class="mt-1.25 text-lead text-pretty wrap-anywhere opacity-85">{lead}</p> }
                    })}
            </div>
        }
        .into_any(),
    };
    view! {
        <div class="grid gap-3">
            <div>{header}</div>
            {children.map(|children| children())}
        </div>
    }
}

/// A word in the bar of a page. `class` gives its weight, and what else is special about it.
#[component]
pub fn BarButton(
    label: impl IntoView + 'static,
    #[prop(default = "shrink-0 font-medium".into(), into)] class: Signal<&'static str>,
    /// For the one that completes what the page is for.
    #[prop(optional)]
    is_main: bool,
    #[prop(optional, into)] disabled: Signal<bool>,
    on_tap: impl FnMut(MouseEvent) + 'static,
) -> impl IntoView {
    let fill = if is_main {
        "bg-action text-on-action"
    } else {
        "glass"
    };
    view! {
        <button
            class=move || {
                format!("pressable min-h-11.5 rounded-full px-3.5 {fill} {}", class.get())
            }
            disabled=disabled
            on:click=on_tap
        >
            {label}
        </button>
    }
}

/// Circular close button in the header of the panel, replacing a floating bottom "Voltar".
#[component]
pub fn HeaderDismiss(
    label: &'static str,
    #[prop(optional, into)] disabled: Signal<bool>,
    on_tap: impl FnMut(MouseEvent) + 'static,
) -> impl IntoView {
    view! {
        <button
            data-dismiss=""
            class="pressable -mt-1 -mr-1 grid size-11 shrink-0 place-items-center rounded-full bg-card"
            aria-label=label
            disabled=disabled
            on:click=on_tap
        >
            <svg
                class="size-5 fill-none stroke-current"
                viewBox="0 0 24 24"
                stroke-width="2.2"
                stroke-linecap="round"
                stroke-linejoin="round"
                aria-hidden="true"
            >
                <path d="M6 6l12 12M18 6L6 18" />
            </svg>
        </button>
    }
}

/// Quiet pill beside the title after a check-in, keeping undo reachable without dominating the
/// panel.
#[component]
pub fn UndoPill(
    label: &'static str,
    #[prop(optional, into)] disabled: Signal<bool>,
    node_ref: NodeRef<html::Button>,
    on_tap: impl FnMut(MouseEvent) + 'static,
) -> impl IntoView {
    view! {
        <button
            node_ref=node_ref
            class="pressable -mt-0.5 inline-flex min-h-11 shrink-0 items-center gap-1.5 rounded-full bg-card px-3.5 text-small font-medium"
            disabled=disabled
            on:click=on_tap
        >
            <svg
                class="size-4 shrink-0 fill-none stroke-current opacity-80"
                viewBox="0 0 24 24"
                stroke-width="2.2"
                stroke-linecap="round"
                stroke-linejoin="round"
                aria-hidden="true"
            >
                <path d="M9 14L4 9l5-5" />
                <path d="M20 20v-7a4 4 0 0 0-4-4H4" />
            </svg>
            <span>{label}</span>
        </button>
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
            // With more lines, the page would scroll on an iPhone with a small screen.
            "mt-3.5 line-clamp-4 wrap-anywhere text-fuel text-pretty"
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
        <section
            data-banner
            class="flex flex-wrap items-center gap-x-3 gap-y-2 rounded-card border border-line bg-sheet py-3 pr-3 pl-4"
        >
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
            class="pressable min-h-11 min-w-0 rounded-full bg-card px-4 py-1.5 font-semibold text-tint wrap-anywhere hyphens-auto"
            disabled=disabled
            on:click=on_tap
        >
            {label}
        </button>
    }
}

const MAIN_ACTION: &str = "pressable grid min-h-14.5 w-full place-items-center rounded-full bg-action px-6 py-2 text-center text-button text-balance text-on-action";

/// The one thing a screen is for. At most one per screen.
#[component]
pub fn MainAction(
    #[prop(into)] label: Signal<String>,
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
/// Inside go a few [`Choice`]s.
#[component]
pub fn Choices(children: Children) -> impl IntoView {
    view! { <div class="flex flex-wrap gap-2.5">{children()}</div> }
}

/// Two or three short [`Choice`]s, each as wide as the others. Once one is too long for that, they
/// wrap. A row of them takes as much room as a [`MainAction`], so that what is below stays in
/// place.
#[component]
pub fn ShortChoices(children: Children) -> impl IntoView {
    view! {
        // A hair less than a third each, so that rounding never parts them.
        <div class="flex flex-wrap gap-2.5 *:min-w-max *:basis-[calc(33%_-_--spacing(1.75))]">
            {children()}
        </div>
    }
}

/// One of the answers. None of them is the loud one.
#[component]
pub fn Choice(
    /// Of a word or two, in smaller letters, so that three fit side by side.
    #[prop(optional)]
    is_short: bool,
    /// Whether it is what holds already. The outline and the tick take no room.
    #[prop(optional)]
    is_current: bool,
    #[prop(into)] label: String,
    /// What it means, or what follows.
    detail: impl IntoView + 'static,
    #[prop(into)] disabled: Signal<bool>,
    on_tap: impl FnMut(MouseEvent) + 'static,
) -> impl IntoView {
    view! {
        <button
            class=if is_short {
                "pressable min-h-14.5 grow rounded-choice bg-card px-1 py-1.5 text-center text-small font-medium"
            } else {
                "pressable min-h-14.5 min-w-0 grow basis-20 rounded-choice bg-card px-3.5 py-2 text-center text-lead font-medium wrap-anywhere aria-[current]:inset-ring-2 aria-[current]:inset-ring-ink"
            }
            aria-current=is_current.then_some("true")
            disabled=disabled
            on:click=on_tap
        >
            <span class=if is_short {
                "block text-lead font-semibold"
            } else {
                "block text-button"
            }>
                <span class="relative">
                    {is_current
                        .then(|| {
                            view! {
                                <svg
                                    class="absolute top-1/2 right-full mr-1 size-4 -translate-y-1/2 fill-none stroke-current"
                                    viewBox="0 0 24 24"
                                    stroke-width="4"
                                    stroke-linecap="round"
                                    stroke-linejoin="round"
                                    aria-hidden="true"
                                >
                                    <path d="M4 13l5 5L20 6" />
                                </svg>
                            }
                        })} {label}
                </span>
            </span>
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
            class="pressable inline-flex min-h-11 items-center justify-center gap-1.5 rounded-full px-2.5 font-medium"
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
        <div class="flex flex-wrap gap-2.5 *:min-h-12.5 *:rounded-half *:min-w-max *:grow *:basis-[calc(50%_-_--spacing(1.5))] *:border-2 *:border-line *:px-1">
            {children()}
        </div>
    }
}

/// One of two or three that is always chosen, applied at once, like an iPhone's segmented control.
/// Once the text is too large for all words side by side, they stand one below the other.
#[component]
pub fn SegmentedControl<T: PartialEq + Copy + Send + Sync + 'static, const COUNT: usize>(
    /// What is chosen, which is only heard.
    label: &'static str,
    choices: [(T, &'static str); COUNT],
    chosen: Signal<T>,
    on_choose: impl Fn(T) + Copy + 'static,
) -> impl IntoView {
    let segment = move |(value, label)| {
        view! {
            <button
                class="pressable min-h-11 min-w-0 flex-1 rounded-full px-2 font-medium -outline-offset-3 aria-pressed:bg-ink aria-pressed:text-sheet"
                aria-pressed=move || (chosen.get() == value).to_string()
                on:click=move |_| on_choose(value)
            >
                {label}
            </button>
        }
    };
    view! {
        <div class="@container">
            <div
                class="flex rounded-half bg-card p-1 @max-[19rem]:flex-col"
                role="group"
                aria-label=label
            >
                {choices.map(segment).collect_view()}
            </div>
        </div>
    }
}

/// One subject on the page of settings: a heading, its [`SettingsGroup`]s, and an optional
/// [`SettingsFooter`].
#[component]
pub fn SettingsSection(
    title: impl IntoView + 'static,
    /// For the focus to go to, once what had it is gone.
    #[prop(optional)]
    heading: NodeRef<html::H2>,
    children: Children,
) -> impl IntoView {
    view! {
        <section class="grid grid-cols-1 gap-2">
            <h2
                node_ref=heading
                tabindex="-1"
                class="mt-4 px-inset text-lead font-semibold outline-none"
            >
                {title}
            </h2>
            {children()}
        </section>
    }
}

/// Rows that belong together, with leading-inset dividers flush to the trailing edge.
#[component]
pub fn SettingsGroup(children: Children) -> impl IntoView {
    view! { <div class="grouped-list overflow-hidden rounded-group bg-card">{children()}</div> }
}

/// What is set, and to what. Nothing to tap.
#[component]
pub fn SettingsRow(label: &'static str, children: Children) -> impl IntoView {
    view! {
        <p class="list-row flex flex-wrap items-center justify-between gap-x-3">
            <span class="wrap-anywhere">{label}</span>
            <span class="wrap-anywhere opacity-80">{children()}</span>
        </p>
    }
}

/// Explains the group above it, outside the card in secondary text.
#[component]
pub fn SettingsFooter(text: impl IntoView + 'static) -> impl IntoView {
    view! { <p class="px-inset text-small text-pretty opacity-80">{text}</p> }
}

/// A row that runs a command when tapped.
#[component]
pub fn SettingsAction(
    label: impl IntoView + 'static,
    /// Accent-tinted text for standalone settings commands (e.g. enabling notifications).
    #[prop(optional)]
    is_tinted: bool,
    /// For one that deletes.
    #[prop(optional)]
    is_destructive: bool,
    #[prop(optional, into)] disabled: Signal<bool>,
    on_tap: impl FnMut(MouseEvent) + 'static,
) -> impl IntoView {
    let color = match (is_destructive, is_tinted) {
        (true, _) => "text-destructive",
        (false, true) => "text-tint",
        (false, false) => "",
    };
    view! {
        <button
            class=format!(
                "pressable-row list-row flex w-full flex-wrap items-center justify-between gap-x-3 text-left font-medium first:rounded-t-group last:rounded-b-group -outline-offset-3 {color}"
            )
            disabled=disabled
            on:click=on_tap
        >
            <span class="wrap-anywhere">{label}</span>
        </button>
    }
}

/// A row that pushes an inner page, with a subtitle value below its label and a trailing
/// disclosure chevron.
#[component]
pub fn SettingsNav(
    label: impl IntoView + 'static,
    on_tap: impl FnMut(MouseEvent) + 'static,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
        <button
            class="pressable-row list-row flex w-full items-center justify-between gap-3 py-2.5 text-left first:rounded-t-group last:rounded-b-group -outline-offset-3"
            on:click=on_tap
        >
            <span class="min-w-0">
                <span class="block font-medium wrap-anywhere">{label}</span>
                {children.map(|children| {
                    view! {
                        " "
                        <span class="mt-0.5 block text-small tabular-nums wrap-anywhere opacity-80">
                            {children()}
                        </span>
                    }
                })}
            </span>
            <svg
                class="size-4 shrink-0 fill-none stroke-current opacity-60"
                viewBox="0 0 24 24"
                stroke-width="2.5"
                stroke-linecap="round"
                stroke-linejoin="round"
                aria-hidden="true"
            >
                <path d="M9 6l6 6-6 6" />
            </svg>
        </button>
    }
}

/// Indeterminate circular activity indicator while content loads.
#[component]
pub fn Spinner() -> impl IntoView {
    view! {
        <span
            class="inline-block size-5 shrink-0 animate-spin rounded-full border-2 border-ink/25 border-t-ink"
            aria-hidden="true"
        ></span>
    }
}

/// The path of a tick on a square of 24.
pub const TICK: &str = "M5 13l5 5L19 7";

/// A small drawing on a square of 24, in the colour of the text around it.
#[derive(Clone, Copy)]
pub enum Icon {
    Notes,
    /// A dumbbell.
    WorkoutPlan,
    Settings,
    Close,
    Back,
    /// Goes back down to the home, where something goes on.
    Down,
    Discard,
    /// One step less or more of a number.
    Minus,
    Plus,
    /// Completes what a sheet is for.
    Done,
    /// What else can be done, such as with a note.
    More,
    /// Empties a field.
    Clear,
}

/// `label` is only heard, by VoiceOver.
#[component]
pub fn IconButton(
    icon: Icon,
    #[prop(into)] label: Signal<String>,
    /// Where it stands, and when.
    #[prop(optional)]
    class: &'static str,
    #[prop(optional)] node_ref: NodeRef<html::Button>,
    on_tap: impl FnMut(MouseEvent) + 'static,
) -> impl IntoView {
    let lines = match icon {
        Icon::Notes => "M5 4h14v11l-5 5H5zM14 20v-5h5M9 9h6M9 13h3",
        Icon::WorkoutPlan => "M7 6v12M17 6v12M3.5 9v6M20.5 9v6M7 12h10",
        Icon::Settings => {
            "M4 8h8.4M17.6 8H20M4 16h2.4M11.6 16H20\
             M12.4 8a2.6 2.6 0 1 0 5.2 0a2.6 2.6 0 1 0 -5.2 0\
             M6.4 16a2.6 2.6 0 1 0 5.2 0a2.6 2.6 0 1 0 -5.2 0"
        }
        Icon::Clear => "M8 8l8 8M16 8L8 16",
        Icon::Close => "M6 6l12 12M18 6L6 18",
        Icon::Back => "M13 5l-7 7 7 7",
        Icon::Down => "M5 9l7 7 7-7",
        Icon::Discard => "M4 7h16M9 7V4h6v3M6 7l1 13h10l1-13",
        Icon::Minus => "M5 12h14",
        Icon::Plus => "M12 5v14M5 12h14",
        Icon::Done => TICK,
        Icon::More => {
            "M4.5 12a.5 .5 0 1 0 1 0a.5 .5 0 1 0 -1 0\
             M11.5 12a.5 .5 0 1 0 1 0a.5 .5 0 1 0 -1 0\
             M18.5 12a.5 .5 0 1 0 1 0a.5 .5 0 1 0 -1 0"
        }
    };
    view! {
        <button
            node_ref=node_ref
            class=format!("pressable grid size-11.5 shrink-0 place-items-center rounded-full {class}")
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
