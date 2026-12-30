//! What every page over the home is in.

use crate::{
    components::{Icon, IconButton},
    i18n::*,
    page_gestures::PageGestures,
    page_layers::{Layer, Layers, Role},
    pages::Pages,
    status_bar::TopEdge,
};
use leptos::{html, prelude::*};
use mavie_rules::Page;

pub const FRAME_ID: &str = "pages";
/// For a field that the title of its page already names.
pub const PAGE_TITLE_ID: &str = "page-title";

/// Slides up over the hill to right below the iPhone's clock, and down again when it is pulled or
/// closed. Its corners are only round while it is away from there. An inner page slides in from the
/// right, within it. A page that takes the place of another one is there at once.
///
/// `view` gives what is in a page, and gets whether that lies below another one: a [`PageBody`],
/// and what must stay in view above it. What takes a finger for itself there tells the
/// [`PageGestures`], which are in the context.
#[component]
pub fn PageFrame<T, A, V>(
    pages: Pages,
    /// Whether a sheet lies over it, which takes it out of reach.
    is_below_sheet: Memo<bool>,
    title: T,
    /// What stands at the trailing end of the bar of a page, if anything.
    action: A,
    view: V,
) -> impl IntoView
where
    T: Fn(Page) -> Signal<String> + Copy + Send + 'static,
    A: Fn(Page) -> Option<AnyView> + Copy + Send + 'static,
    V: Fn(Page, Memo<bool>) -> AnyView + Copy + Send + 'static,
{
    let frame = NodeRef::new();
    let layers = Layers::new(pages);
    let edge = expect_context::<TopEdge>();
    let gestures = PageGestures::new(frame, layers, pages, edge.shows_home);
    provide_context(gestures);
    view! {
        // Clipped rather than hidden: typing can't scroll what is clipped.
        <div
            id=FRAME_ID
            node_ref=frame
            inert=is_below_sheet
            data-is-away=move || edge.shows_home.get().to_string()
            class="fixed z-10 inset-x-0 top-[env(safe-area-inset-top)] bottom-0 mx-auto max-w-app animate-slide-up overflow-clip bg-sheet shadow-page data-[is-away=true]:rounded-t-sheet"
            on:touchstart=move |event| gestures.began(&event)
            on:touchmove=move |event| gestures.moved(&event)
            on:touchend=move |event| gestures.ended(&event)
            on:touchcancel=move |_| gestures.give_up()
        >
            <For each=move || layers.seen() key=|layer| layer.id let:layer>
                <PageLayer layer layers gestures title=title(layer.page) action=action(layer.page) view />
            </For>
        </div>
    }
}

/// The title at the top of what scrolls in a page, for its [`PageBody`].
#[derive(Clone, Copy)]
struct LargeTitle {
    text: Signal<String>,
    /// Whether it has scrolled away below the bar.
    is_gone: RwSignal<bool>,
}

/// One of the pages. Only the upper one is within reach.
#[component]
fn PageLayer<V>(
    layer: Layer,
    layers: Layers,
    gestures: PageGestures,
    title: Signal<String>,
    action: Option<AnyView>,
    view: V,
) -> impl IntoView
where
    V: Fn(Page, Memo<bool>) -> AnyView + Copy + Send + 'static,
{
    let i18n = use_i18n();
    let page = NodeRef::<html::Main>::new();
    let role = Memo::new(move |_| layers.role(layer));
    let is_covered = Memo::new(move |_| role.get() != Role::Top);
    Effect::new(move |was: Option<Role>| {
        let is = role.get();
        if let Some(page) = page.get_untracked().filter(|_| was != Some(is)) {
            gestures.forget_swipe();
            layers.change(layer, &page, was, is);
        }
        is
    });
    let on_tap = move |_| gestures.close();
    // An inner page has its title in the bar from the start, and a page with a header of its own
    // brings its title too. Any other, and an exercise with its long name, has a large one, which
    // goes into the bar once it has scrolled away.
    let has_large_title = !layer.is_inner || layer.page == Page::RoutineExercise;
    let large_title = (has_large_title && !has_own_header(layer.page)).then(|| LargeTitle {
        text: title,
        is_gone: RwSignal::new(false),
    });
    provide_context(large_title);
    let has_action = action.is_some();
    let header = (!has_own_header(layer.page)).then(|| {
        let title = match large_title {
            Some(LargeTitle { is_gone, .. }) => view! {
                <span
                    aria-hidden="true"
                    class="line-clamp-1 min-w-0 text-center text-lead font-semibold wrap-anywhere hyphens-auto @max-[19rem]:text-small opacity-0 transition-opacity data-[is-seen=true]:opacity-100"
                    data-is-seen=move || is_gone.get().to_string()
                >
                    {title}
                </span>
            }
            .into_any(),
            None => view! {
                <h1
                    id=move || (!is_covered.get()).then_some(PAGE_TITLE_ID)
                    // The owner gives a Routine its name, which can be too long for the bar.
                    class="min-w-0 text-center text-lead font-semibold wrap-anywhere hyphens-auto @max-[19rem]:text-small data-[is-name=true]:line-clamp-1"
                    data-is-name=(layer.page == Page::Routine).to_string()
                >
                    {title}
                </h1>
            }
            .into_any(),
        };
        let (icon, label) = if layer.is_inner {
            (Icon::Back, t_string!(i18n, back))
        } else {
            (Icon::Close, t_string!(i18n, close))
        };
        view! {
            <PageHeader class="grid grid-cols-[1fr_auto_1fr] items-center gap-2 px-5">
                <IconButton class="glass" icon label on_tap />
                {title}
                <div
                    // A long title leaves an action its whole width.
                    class="relative flex min-w-11.5 justify-end data-[has-action=true]:min-w-max"
                    data-has-action=has_action.to_string()
                >
                    // What pulling the page down does, for VoiceOver and the keyboard.
                    {layer
                        .is_inner
                        .then(|| {
                            view! {
                                <IconButton
                                    attr:data-unseen="true"
                                    // Below the bar where something else has its place there.
                                    class=if has_action {
                                        "glass not-focus-visible:sr-only absolute top-full right-0"
                                    } else {
                                        "glass not-focus-visible:sr-only"
                                    }
                                    icon=Icon::Close
                                    label=t_string!(i18n, close)
                                    on_tap=move |_| gestures.close_all()
                                />
                            }
                        })} {action}
                </div>
            </PageHeader>
        }
    });
    view! {
        <main
            node_ref=page
            inert=is_covered
            class="absolute inset-0 isolate flex flex-col bg-sheet shadow-page"
        >
            {header}
            {view(layer.page, is_covered)}
        </main>
    }
}

/// Whether the page brings its own bar and title, because its buttons are its own.
fn has_own_header(page: Page) -> bool {
    matches!(page, Page::WriteFuel | Page::Workout)
}

/// The bar of a page: only what is in it, floating over what scrolls below and fades there. It is
/// as high as `--spacing-bar` as long as its title has one line. It never scrolls itself, so no
/// finger on it is the browser's.
#[component]
pub fn PageHeader(class: &'static str, children: Children) -> impl IntoView {
    view! {
        <header class="@container relative z-10 shrink-0 touch-none before:pointer-events-none before:absolute before:inset-x-0 before:top-0 before:-bottom-4 before:-z-10 before:bg-linear-to-b before:from-sheet before:from-70% before:to-transparent">
            <div class="flex justify-center pt-2 pb-0.5" aria-hidden="true">
                <span class="h-1.25 w-9 rounded-full bg-ink/20"></span>
            </div>
            <div class=format!("pt-1 pb-1.5 {class}")>{children()}</div>
        </header>
    }
}

/// The part of a page that scrolls, also below the bar. Below another page it stays where it was,
/// also if what is in it goes away and comes again, which is what `has_screen` tells. It begins at
/// its top again when `to_top` goes off.
#[component]
pub fn PageBody(
    is_covered: Memo<bool>,
    has_screen: Memo<bool>,
    to_top: Option<Trigger>,
    children: Children,
) -> impl IntoView {
    let body = NodeRef::<html::Div>::new();
    let large_title = use_context::<Option<LargeTitle>>().flatten();
    let title = NodeRef::<html::H1>::new();
    let on_scroll = move |_| {
        if let Some(LargeTitle { is_gone, .. }) = large_title
            && let (Some(body), Some(title)) = (body.get_untracked(), title.get_untracked())
        {
            let is = body.scroll_top() >= title.offset_height();
            if is_gone.get_untracked() != is {
                is_gone.set(is);
            }
        }
    };
    let was_at = StoredValue::new(0);
    Effect::new(move |was_covered: Option<bool>| {
        let is_covered = is_covered.get();
        has_screen.track();
        if let Some(body) = body.get_untracked() {
            if was_covered == Some(true) {
                // Once the content is there too, which may come back as the page above goes.
                request_animation_frame(move || {
                    if let Some(was_at) = was_at.try_get_value() {
                        body.set_scroll_top(was_at);
                    }
                });
            } else if is_covered {
                was_at.set_value(body.scroll_top());
            }
        }
        is_covered
    });
    Effect::new(move |was: Option<()>| {
        let Some(to_top) = to_top else {
            return;
        };
        to_top.track();
        if let Some(body) = body.get_untracked().filter(|_| was.is_some()) {
            was_at.set_value(0);
            body.set_scroll_top(0);
        }
    });
    view! {
        <div
            node_ref=body
            data-scrolls=""
            class="-mt-bar flex min-h-0 grow touch-pan-y scroll-pt-bar flex-col overflow-y-auto overscroll-contain px-5 pt-[calc(var(--spacing-bar)+--spacing(2))] pb-[max(--spacing(6),env(safe-area-inset-bottom))] has-[[data-dock]]:pb-0"
            on:scroll=on_scroll
        >
            {large_title
                .map(|LargeTitle { text, .. }| {
                    view! {
                        <h1
                            id=move || (!is_covered.get()).then_some(PAGE_TITLE_ID)
                            node_ref=title
                            class="shrink-0 pb-3 text-title wrap-anywhere hyphens-auto"
                        >
                            {text}
                        </h1>
                    }
                })}
            {children()}
        </div>
    }
}
