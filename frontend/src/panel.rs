//! The home's panel: what there is to say and do, over the lower edge of the picture. It keeps its
//! height wherever it can. Where it can't it glides, and takes the picture along.
//!
//! The browser puts everything in its new place at once, and only what is seen goes there by
//! `transform`, from where it was. So nothing waits for a movement, and all can be tapped
//! meanwhile.

use crate::{
    motion::wants_stillness,
    page_motion::{Axis, slide_as_one, start_at, stop, time_for},
};
use js_sys::Function;
use leptos::{
    html,
    prelude::*,
    wasm_bindgen::{JsCast, closure::Closure},
    web_sys::{Element, HtmlElement},
};
use std::time::Duration;
use web_sys::{MutationObserver, MutationObserverInit, ResizeObserver};

/// By when old words are gone, a little after `--animate-leave` ends.
const LEFT_AFTER: Duration = Duration::from_millis(150);
/// What moved less than this, in pixels, hasn't moved.
const MOVED: f64 = 0.5;

/// Never lower than a typical home, which is what `--spacing-panel` says and what the picture is
/// drawn for ([`Scene`](crate::scene::Scene)).
#[component]
pub fn Panel(
    /// Glides along. Nothing in it may depend on how high the panel is.
    picture: NodeRef<html::Div>,
    /// Whether it stays as high as it was, because it isn't known yet what comes next.
    #[prop(into)]
    keeps_height: Signal<bool>,
    /// What changes. Its first element is what Mavie says, with the answers. When the words there
    /// change, the old ones fade before the new ones come.
    message: AnyView,
    /// What stands on the lower edge and never moves.
    children: Children,
) -> impl IntoView {
    let glide = Glide {
        room: NodeRef::new(),
        moving: [NodeRef::new(), NodeRef::new(), picture],
        was: StoredValue::new(None),
    };
    let words = Words {
        holder: NodeRef::new(),
        were: StoredValue::new_local(None),
    };
    glide.watch();
    words.watch();
    let kept = move || {
        if !keeps_height.get() {
            return None;
        }
        let height = glide.was.with_value(|was| Some(was.as_ref()?.height));
        height.map(|it| format!("{it}px"))
    };
    let [back, all_words, _] = glide.moving;
    view! {
        <div
            node_ref=glide.room
            class="relative -mt-7 flex min-h-panel flex-col px-5 pt-5.5 pb-[max(--spacing(5),env(safe-area-inset-bottom))]"
            style:min-height=kept
        >
            // It goes on far below the screen, so that no gap opens there on the way down.
            <div
                node_ref=back
                data-panel
                class="absolute inset-x-0 top-0 -bottom-[100dvh] rounded-t-sheet bg-sheet"
            ></div>
            // What is on its way may only go past the foot out of sight.
            <div class="relative grow pb-1.5 [clip-path:inset(-200vh_-100vw_0)]">
                <div node_ref=all_words data-words class="relative">
                    <div node_ref=words.holder data-message class="animate-enter">
                        {message}
                    </div>
                </div>
            </div>
            <div class="relative">{children()}</div>
        </div>
    }
}

/// Calls `changed` whenever the observer that `start` makes for `element` tells of something.
/// `stop` ends that.
fn watch<Observer: 'static>(
    element: NodeRef<html::Div>,
    changed: impl Fn() + 'static,
    start: impl Fn(&Element, &Function) -> Option<Observer> + 'static,
    stop: fn(&Observer),
) {
    let changed = Closure::<dyn Fn()>::new(changed);
    let kept = StoredValue::new_local((None, changed));
    Effect::new(move |_| {
        if let Some(element) = element.get() {
            kept.update_value(|(observer, changed)| {
                *observer = start(&element, changed.as_ref().unchecked_ref());
            });
        }
    });
    on_cleanup(move || {
        kept.with_value(|(observer, _)| {
            if let Some(observer) = observer {
                stop(observer);
            }
        });
    });
}

/// Moves what is seen of the panel, and the picture, by the same way at the same time.
#[derive(Clone, Copy)]
struct Glide {
    /// What the browser lays out. It isn't moved itself, so that it can be measured at any time.
    room: NodeRef<html::Div>,
    moving: [NodeRef<html::Div>; 3],
    was: StoredValue<Option<Layout>>,
}

#[derive(Clone, Copy, PartialEq)]
struct Layout {
    /// How far down the panel begins.
    top: f64,
    height: f64,
    /// Width and height of the picture. They only change with the screen or the size of the text.
    picture: (i32, i32),
}

impl Glide {
    /// The observer tells after everything has its new place, and before that is drawn.
    fn watch(self) {
        let start = |room: &Element, changed: &Function| {
            let observer = ResizeObserver::new(changed).ok()?;
            observer.observe(room);
            Some(observer)
        };
        watch(
            self.room,
            move || self.go(),
            start,
            ResizeObserver::disconnect,
        );
    }

    fn layout(self) -> Option<Layout> {
        let room = self.room.get_untracked()?;
        let [.., picture] = self.moving;
        let picture = picture.get_untracked()?;
        let place = room.get_bounding_client_rect();
        // The page may be scrolled.
        let above = room.parent_element()?.get_bounding_client_rect();
        Some(Layout {
            top: place.top() - above.top(),
            height: place.height(),
            picture: (picture.offset_width(), picture.offset_height()),
        })
    }

    fn go(self) {
        let Some(is) = self.layout() else {
            return;
        };
        let Some(was) = self.was.try_update_value(|was| was.replace(is)).flatten() else {
            return;
        };
        let way = was.top - is.top;
        // On another screen, or with other letters, there is no way from one to the other.
        if was.picture != is.picture || way.abs() < MOVED || wants_stillness() {
            return;
        }
        let parts = self.moving.map(|part| part.get_untracked());
        let parts: Vec<HtmlElement> = parts.into_iter().flatten().map(Into::into).collect();
        for part in &parts {
            // It may still be on its way from the last time.
            let left = stop(part, Axis::Down);
            start_at(part, Axis::Down, left + way);
        }
        // As fast at first as a page that a button moves.
        slide_as_one(parts, Axis::Down, time_for(way, None), 2., None);
    }
}

/// Lets the old words go before the new ones come.
#[derive(Clone, Copy)]
struct Words {
    holder: NodeRef<html::Div>,
    /// How they looked after the last change, and what they said.
    were: StoredValue<Option<(Element, String)>, LocalStorage>,
}

impl Words {
    /// The observer tells after a change, and before that is drawn. The app may change words in
    /// place, so what was there is only known from a copy.
    fn watch(self) {
        let start = move |holder: &Element, changed: &Function| {
            self.change();
            let observer = MutationObserver::new(changed).ok()?;
            let of = MutationObserverInit::new();
            of.set_child_list(true);
            of.set_character_data(true);
            of.set_subtree(true);
            observer.observe_with_options(holder, &of).ok()?;
            Some(observer)
        };
        watch(
            self.holder,
            move || self.change(),
            start,
            MutationObserver::disconnect,
        );
    }

    fn change(self) {
        let Some(holder) = self.holder.get_untracked() else {
            return;
        };
        let message = holder.first_element_child();
        // What is set in the welcome changes words without saying anything new.
        let said = |it: Element| it.get_attribute("data-said").or_else(|| it.text_content());
        let say = message.and_then(said).unwrap_or_default();
        let copy = holder.clone_node_with_deep(true).ok();
        let Some(copy) = copy.and_then(|it| it.dyn_into::<Element>().ok()) else {
            return;
        };
        let were = self
            .were
            .try_update_value(|were| were.replace((copy, say.clone())))
            .flatten();
        // Another device, or the time, may change what they don't show.
        if let Some((old, said)) = were.filter(|(_, said)| *said != say)
            && !said.is_empty()
            && !wants_stillness()
        {
            leave(&holder, &old);
        }
    }
}

/// Shows `old` once more, in the place of `holder`, while it goes. The words in `holder` come then.
fn leave(holder: &HtmlElement, old: &Element) {
    let Some(parent) = holder.parent_element() else {
        return;
    };
    // Those that went before are hardly seen by now.
    if let Ok(Some(older)) = parent.query_selector("[data-leaving]") {
        older.remove();
    }
    // They may not have been all there yet.
    let style = window().get_computed_style(holder).ok().flatten();
    let seen = style.and_then(|style| style.get_property_value("opacity").ok());
    _ = old.remove_attribute("data-message");
    for (name, value) in [
        ("data-leaving", ""),
        ("inert", ""),
        ("aria-hidden", "true"),
        ("style", &format!("opacity: {}", seen.unwrap_or_default())),
        (
            "class",
            "pointer-events-none absolute inset-x-0 top-0 animate-leave",
        ),
    ] {
        _ = old.set_attribute(name, value);
    }
    _ = parent.append_child(old);
    let old = old.clone();
    set_timeout(move || old.remove(), LEFT_AFTER);

    let style = holder.style();
    _ = style.set_property("animation", "none");
    // Without this it would go on instead of beginning anew.
    holder.offset_height();
    _ = style.remove_property("animation");
}
