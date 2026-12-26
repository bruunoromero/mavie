//! What every page over the home is in.

use crate::{
    components::{Icon, IconButton},
    i18n::*,
    page_gestures::{PageGestures, leave_field},
    page_layers::{Layer, Layers, Role},
    pages::Pages,
};
use leptos::{html, prelude::*};
use mavie_rules::Page;

pub const FRAME_ID: &str = "pages";
/// For a field that the title of its page already names.
pub const PAGE_TITLE_ID: &str = "page-title";

/// Slides up over the hill, whose sky stays visible above it, and down again when it is pulled or
/// closed. An inner page slides in from the right, within it. A page that takes the place of
/// another one is there at once.
///
/// `view` gives what is in a page, and gets whether that lies below another one: a [`PageBody`],
/// and what must stay in view above it. What takes a finger for itself there tells the
/// [`PageGestures`], which are in the context.
#[component]
pub fn PageFrame<T, V>(pages: Pages, title: T, view: V) -> impl IntoView
where
    T: Fn(Page) -> Signal<&'static str> + Copy + Send + 'static,
    V: Fn(Page, Memo<bool>) -> AnyView + Copy + Send + 'static,
{
    let frame = NodeRef::new();
    let layers = Layers::new(pages);
    let gestures = PageGestures::new(frame, layers, pages);
    provide_context(gestures);
    view! {
        // Clipped rather than hidden: typing can't scroll what is clipped.
        <div
            id=FRAME_ID
            node_ref=frame
            class="fixed z-10 inset-x-0 top-[max(--spacing(13.5),calc(env(safe-area-inset-top)+--spacing(4)))] bottom-0 mx-auto max-w-app animate-slide-up overflow-clip rounded-t-sheet bg-sheet shadow-page"
            on:touchstart=move |event| gestures.began(&event)
            on:touchmove=move |event| gestures.moved(&event)
            on:touchend=move |event| gestures.ended(&event)
            on:touchcancel=move |_| gestures.give_up()
        >
            <For each=move || layers.seen() key=|layer| layer.id let:layer>
                <PageLayer layer layers gestures title=title(layer.page) view />
            </For>
        </div>
    }
}

/// One of the pages. Only the upper one is within reach.
#[component]
fn PageLayer<V>(
    layer: Layer,
    layers: Layers,
    gestures: PageGestures,
    title: Signal<&'static str>,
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
            if is != Role::Top {
                leave_field(&page);
            }
            layers.change(layer, &page, was, is);
        }
        is
    });
    let title = view! {
        <h1
            id=move || (!is_covered.get()).then_some(PAGE_TITLE_ID)
            class="min-w-0 text-title wrap-anywhere hyphens-auto"
        >
            {title}
        </h1>
    };
    let on_tap = move |_| gestures.close();
    // The header never scrolls, so no finger on it is the browser's. Its padding lines up the
    // drawing of the icon with the content, not the room to tap.
    let header = if layer.is_inner {
        view! {
            <header class="flex shrink-0 touch-none items-center pt-3.5 pr-5 pb-1.5 pl-1.25">
                <IconButton icon=Icon::Back label=t_string!(i18n, back) on_tap />
                {title}
            </header>
        }
        .into_any()
    } else {
        view! {
            <header class="flex shrink-0 touch-none items-center justify-between gap-2 pt-3.5 pr-1.25 pb-1.5 pl-5">
                {title} <IconButton icon=Icon::Close label=t_string!(i18n, close) on_tap />
            </header>
        }
        .into_any()
    };
    view! {
        <main
            node_ref=page
            inert=is_covered
            class="absolute inset-0 flex flex-col rounded-t-sheet bg-sheet shadow-page"
        >
            {header}
            {view(layer.page, is_covered)}
        </main>
    }
}

/// The part of a page that scrolls. Below another page it stays where it was, also if what is in it
/// goes away and comes again, which is what `has_screen` tells.
#[component]
pub fn PageBody(
    is_covered: Memo<bool>,
    has_screen: Memo<bool>,
    children: Children,
) -> impl IntoView {
    let body = NodeRef::<html::Div>::new();
    let was_at = StoredValue::new(0);
    Effect::new(move |was_covered: Option<bool>| {
        let is_covered = is_covered.get();
        has_screen.track();
        if let Some(body) = body.get_untracked().filter(|_| is_covered) {
            if was_covered == Some(true) {
                // Once the content is there too.
                request_animation_frame(move || body.set_scroll_top(was_at.get_value()));
            } else {
                was_at.set_value(body.scroll_top());
            }
        }
        is_covered
    });
    view! {
        <div
            node_ref=body
            class="flex min-h-0 grow touch-pan-y flex-col overflow-y-auto overscroll-contain px-5 pt-2 pb-[max(--spacing(6),env(safe-area-inset-bottom))] has-[[data-dock]]:pb-0"
        >
            {children()}
        </div>
    }
}
