//! The exercises of a Routine while it is edited: a finger on the lines at the end of a row drags
//! it to another place, and two buttons that only VoiceOver and the keyboard find do the same.

use crate::{
    components::SettingsGroup,
    exercises::exercise_name,
    fuel_editor::focus_unless_typing,
    i18n::*,
    page_gestures::PageGestures,
    routine_page::{DeleteQuestion, OpenRoutine},
};
use leptos::{
    html,
    prelude::*,
    wasm_bindgen::JsCast,
    web_sys::{Element, HtmlElement, PointerEvent, TouchEvent},
};
use mavie_rules::{Exercise, Routine};

/// So close to the edge of what is seen, in pixels, a dragged row scrolls the page, by so much in
/// each frame. At the top that begins below the bar.
const SCROLLS_NEAR: f64 = 70.;
const SCROLLS_BY: f64 = 6.;

/// A row under way. All places are those in the page, however far that is scrolled.
#[derive(Clone, PartialEq)]
struct Drag {
    exercise: Exercise,
    pointer: i32,
    from: usize,
    to: usize,
    /// Of the finger: where it came down, and where on the screen it is.
    start: f64,
    finger: f64,
    /// How far the row is from its place.
    offset: f64,
    /// Where each row began, and how high it is.
    rows: Vec<(f64, f64)>,
}

impl Drag {
    /// How far it can go without leaving the list, up and down.
    fn room(&self) -> (f64, f64) {
        let (top, height) = self.rows[self.from];
        let first = self.rows.first().map_or(top, |row| row.0);
        let end = self.rows.last().map_or(top + height, |row| row.0 + row.1);
        (first - top, end - top - height)
    }

    /// It takes the place of each row whose middle it covers.
    fn follow(&mut self, scrolled: f64) {
        let (up, down) = self.room();
        self.offset = (self.finger + scrolled - self.start).clamp(up, down);
        let (top, height) = self.rows[self.from];
        let (top, end) = (top + self.offset, top + self.offset + height);
        let middles = self.rows.iter().map(|(top, height)| top + height / 2.);
        let middles: Vec<_> = middles.collect();
        let above = middles[..self.from].iter().filter(|it| **it > top).count();
        let below = middles[self.from + 1..]
            .iter()
            .filter(|it| **it < end)
            .count();
        self.to = self.from + below - above;
    }

    /// How far the row at `index` gives way.
    fn shift(&self, index: usize) -> f64 {
        let height = self.rows[self.from].1;
        if index == self.from {
            self.offset
        } else if (self.from + 1..=self.to).contains(&index) {
            -height
        } else if (self.to..self.from).contains(&index) {
            height
        } else {
            0.
        }
    }

    /// How far the row is from the place that it takes when it is let go now.
    fn left(&self) -> f64 {
        let heights = |range: std::ops::Range<usize>| -> f64 {
            self.rows[range].iter().map(|row| row.1).sum()
        };
        let place = if self.to > self.from {
            heights(self.from + 1..self.to + 1)
        } else {
            -heights(self.to..self.from)
        };
        self.offset - place
    }
}

/// How much of its top the bar covers, which grows with the text.
fn bar(scroller: &Element) -> f64 {
    let style = window().get_computed_style(scroller).ok().flatten();
    let bar = style.and_then(|it| it.get_property_value("scroll-padding-top").ok());
    let bar = bar.and_then(|it| it.strip_suffix("px")?.parse().ok());
    bar.unwrap_or_default()
}

#[derive(Clone, Copy)]
struct Dragging {
    list: NodeRef<html::Div>,
    drag: RwSignal<Option<Drag>>,
    /// The row that was let go, and how far it still is from its place. It slides there.
    settling: RwSignal<Option<(Exercise, f64)>>,
    gestures: PageGestures,
    open_routine: OpenRoutine,
}

impl Dragging {
    fn scroller(self) -> Option<Element> {
        self.list.get_untracked()?.closest("[data-scrolls]").ok()?
    }

    fn scrolled(self) -> f64 {
        self.scroller().map_or(0., |it| it.scroll_top().into())
    }

    fn begin(self, event: &PointerEvent, exercise: &Exercise) {
        let is_plain = event.is_primary() && event.button() == 0;
        let is_free = self.drag.with_untracked(Option::is_none) && !self.gestures.has_touch();
        let routine = untrack(|| self.open_routine.routine());
        let from =
            routine.and_then(|it| it.exercises.iter().position(|it| it.exercise == *exercise));
        let (Some(from), Some(list)) = (from, self.list.get_untracked()) else {
            return;
        };
        if !is_plain || !is_free {
            return;
        }
        // A finger is followed anyway, a mouse only so.
        if let Some(handle) = event.target().and_then(|it| it.dyn_into::<Element>().ok()) {
            _ = handle.set_pointer_capture(event.pointer_id());
        }
        let scrolled = self.scrolled();
        let rows = list.children();
        let rows: Vec<_> = (0..rows.length())
            .filter_map(|index| rows.item(index))
            .map(|row| {
                let place = row.get_bounding_client_rect();
                (place.top() + scrolled, place.height())
            })
            .collect();
        if from >= rows.len() {
            return;
        }
        let finger = f64::from(event.client_y());
        self.settling.set(None);
        self.drag.set(Some(Drag {
            exercise: exercise.clone(),
            pointer: event.pointer_id(),
            from,
            to: from,
            start: finger + scrolled,
            finger,
            offset: 0.,
            rows,
        }));
        self.scroll_along();
    }

    fn is_by(self, event: &PointerEvent) -> bool {
        let pointer = event.pointer_id();
        self.drag
            .with_untracked(|drag| drag.as_ref().is_some_and(|it| it.pointer == pointer))
    }

    fn follow(self, event: &PointerEvent) {
        if self.is_by(event) {
            let scrolled = self.scrolled();
            self.drag.update(|drag| {
                if let Some(drag) = drag {
                    drag.finger = event.client_y().into();
                    drag.follow(scrolled);
                }
            });
        }
    }

    /// Goes on until the row is let go.
    fn scroll_along(self) {
        request_animation_frame(move || {
            let Some(Some(drag)) = self.drag.try_get_untracked() else {
                return;
            };
            if let Some(scroller) = self.scroller() {
                let seen = scroller.get_bounding_client_rect();
                let (up, down) = drag.room();
                let by = if drag.offset < 0.
                    && drag.offset > up
                    && drag.finger < seen.top() + bar(&scroller) + SCROLLS_NEAR
                {
                    -SCROLLS_BY
                } else if drag.offset > 0.
                    && drag.offset < down
                    && drag.finger > seen.bottom() - SCROLLS_NEAR
                {
                    SCROLLS_BY
                } else {
                    0.
                };
                if by != 0. {
                    scroller.set_scroll_top(scroller.scroll_top() + by as i32);
                    let scrolled = self.scrolled();
                    self.drag.update(|drag| {
                        if let Some(drag) = drag {
                            drag.follow(scrolled);
                        }
                    });
                }
            }
            self.scroll_along();
        });
    }

    /// `counts` is whether the finger let go, and wasn't interrupted.
    fn end(self, event: &PointerEvent, counts: bool) {
        if !self.is_by(event) {
            return;
        }
        let Some(mut drag) = self.drag.try_update(Option::take).flatten() else {
            return;
        };
        // Another device may have changed the list meanwhile.
        let routine = untrack(|| self.open_routine.routine());
        let is_same = routine.is_some_and(|it| {
            it.exercises.len() == drag.rows.len()
                && it.exercises[drag.from].exercise == drag.exercise
        });
        if !counts || !is_same {
            drag.to = drag.from;
        }
        self.settling
            .set(Some((drag.exercise.clone(), drag.left())));
        self.open_routine
            .change(|routine| routine.with_moved(&drag.exercise, drag.to));
        request_animation_frame(move || {
            // Where it was let go must have been drawn, or nothing slides.
            if let Some(list) = self.list.try_get_untracked().flatten() {
                _ = list.offset_height();
            }
            _ = self.settling.try_set(Some((drag.exercise, 0.)));
        });
    }
}

/// The rows, each with a way to take it out.
#[component]
pub fn ExerciseOrder(open_routine: OpenRoutine, routine: Memo<Option<Routine>>) -> impl IntoView {
    let i18n = use_i18n();
    let list = NodeRef::<html::Div>::new();
    let dragging = Dragging {
        list,
        drag: RwSignal::new(None),
        settling: RwSignal::new(None),
        gestures: expect_context(),
        open_routine,
    };
    let exercises = Memo::new(move |_| {
        let all = routine.get().map(|it| it.exercises).unwrap_or_default();
        all.into_iter().map(|it| it.exercise).collect::<Vec<_>>()
    });
    // Only for VoiceOver.
    let said = RwSignal::new(String::new());
    let move_to = Callback::new(move |(exercise, to, is_up): (Exercise, usize, bool)| {
        open_routine.change(|routine| routine.with_moved(&exercise, to));
        let name = exercise_name(i18n, &exercise);
        said.set(t_string!(
            i18n,
            routine.moved,
            exercise = name.as_str(),
            place = to + 1,
            count = exercises.with_untracked(Vec::len)
        ));
        // Its row took another place in the page, and the focus was lost with that.
        let ways = if is_up {
            ["up", "down"]
        } else {
            ["down", "up"]
        };
        focus_in(list, to, &ways.map(|way| format!("[data-moves={way}]")));
    });
    view! {
        <SettingsGroup {..} node_ref=list>
            <For
                each=move || exercises.get()
                key=|exercise| format!("{exercise:?}")
                let:exercise
            >
                <ExerciseRow dragging exercises exercise move_to />
            </For>
        </SettingsGroup>
        <p role="status" class="sr-only">
            {said}
        </p>
    }
}

/// Once the rows are in their places.
fn focus_in(list: NodeRef<html::Div>, row: usize, what: &[String]) {
    let what = what.to_vec();
    request_animation_frame(move || {
        let row = || {
            list.try_get_untracked()
                .flatten()?
                .children()
                .item(row as u32)
        };
        let mut found = what.iter().filter_map(|it| row()?.query_selector(it).ok()?);
        if let Some(button) = found.next() {
            focus_unless_typing(button.unchecked_ref::<HtmlElement>());
        }
    });
}

#[component]
fn ExerciseRow(
    dragging: Dragging,
    exercises: Memo<Vec<Exercise>>,
    exercise: Exercise,
    move_to: Callback<(Exercise, usize, bool)>,
) -> impl IntoView {
    let i18n = use_i18n();
    let Dragging {
        list,
        drag,
        settling,
        open_routine,
        ..
    } = dragging;
    let name = exercise_name(i18n, &exercise);
    let exercise = StoredValue::new(exercise);
    let is_it = move |it: &Exercise| exercise.with_value(|exercise| exercise == it);
    let index = Memo::new(move |was: Option<&usize>| {
        let index = exercises.with(|all| all.iter().position(is_it));
        index.or(was.copied()).unwrap_or_default()
    });
    let is_dragged = move || drag.with(|it| it.as_ref().is_some_and(|it| is_it(&it.exercise)));
    // How far it still is from the place where it was let go.
    let left = move || settling.with(|it| it.as_ref().filter(|it| is_it(&it.0)).map(|it| it.1));
    let offset = move || {
        let shift = drag.with(|drag| drag.as_ref().map(|drag| drag.shift(index.get())));
        shift.or(left()).filter(|offset| *offset != 0.)
    };
    // The others give way, and the one that was let go slides into its place.
    let slides =
        move || drag.with(Option::is_some) && !is_dragged() || left().is_some_and(|it| it == 0.);

    let remove = NodeRef::<html::Button>::new();
    let asks = RwSignal::new(false);
    let on_remove = move |_| {
        let at = index.get_untracked();
        if open_routine.remove(&exercise.get_value(), asks) {
            let left = exercises.with_untracked(Vec::len);
            focus_in(list, at.min(left - 1), &["[data-removes]".to_owned()]);
        }
    };
    let label = name.clone();
    let way = move |is_up: bool| {
        let name = &label;
        let label = if is_up {
            t_string!(i18n, routine.move_up, exercise = name.as_str())
        } else {
            t_string!(i18n, routine.move_down, exercise = name.as_str())
        };
        let can = move || {
            if is_up {
                index.get() > 0
            } else {
                index.get() + 1 < exercises.with(Vec::len)
            }
        };
        let on_tap = move |_| {
            let at = index.get_untracked();
            move_to.run((
                exercise.get_value(),
                if is_up { at - 1 } else { at + 1 },
                is_up,
            ));
        };
        view! {
            <Show when=can>
                <button
                    data-unseen="true"
                    data-moves=if is_up { "up" } else { "down" }
                    class="pressable not-focus-visible:sr-only absolute inset-0 grid place-items-center rounded-full bg-card -outline-offset-3"
                    aria-label=label.clone()
                    on:click=on_tap
                >
                    <svg
                        class="size-5 fill-none stroke-current"
                        viewBox="0 0 24 24"
                        stroke-width="2.4"
                        stroke-linecap="round"
                        stroke-linejoin="round"
                        aria-hidden="true"
                    >
                        <path d=if is_up { "M12 19V5M6 11l6-6 6 6" } else { "M12 5v14M6 13l6 6 6-6" } />
                    </svg>
                </button>
            </Show>
        }
    };
    // The page would follow the finger, or scroll. A second finger is the page's to know of.
    let keep = |event: &TouchEvent| {
        if event.touches().length() == 1 {
            event.stop_propagation();
        }
    };
    view! {
        <div
            class="list-row relative flex items-center gap-2 bg-card data-[is-dragged=true]:z-10 data-[is-dragged=true]:shadow-lifted data-[slides=true]:transition-transform"
            data-is-dragged=move || is_dragged().to_string()
            data-slides=move || slides().to_string()
            style:transform=move || offset().map(|by| format!("translateY({by}px)"))
        >
            <button
                node_ref=remove
                data-removes=""
                class="pressable -ml-2.5 grid size-11 shrink-0 place-items-center rounded-full -outline-offset-3"
                aria-label=t_string!(i18n, routine.remove, exercise = name.as_str())
                on:click=on_remove
            >
                <svg
                    class="size-6 rounded-full bg-destructive fill-none stroke-sheet"
                    viewBox="0 0 24 24"
                    stroke-width="2.6"
                    stroke-linecap="round"
                    aria-hidden="true"
                >
                    <path d="M7.5 12h9" />
                </svg>
            </button>
            <span class="min-w-0 grow font-medium wrap-anywhere hyphens-auto">{name}</span>
            <span class="relative -mr-2.5 size-11 shrink-0">
                <span
                    data-drags=""
                    class="grid size-11 cursor-grab touch-none place-items-center"
                    aria-hidden="true"
                    on:pointerdown=move |event| exercise.with_value(|it| dragging.begin(&event, it))
                    on:pointermove=move |event| dragging.follow(&event)
                    on:pointerup=move |event| dragging.end(&event, true)
                    on:pointercancel=move |event| dragging.end(&event, false)
                    on:touchstart=move |event| keep(&event)
                    on:touchmove=move |event| {
                        keep(&event);
                        if event.cancelable() {
                            event.prevent_default();
                        }
                    }
                >
                    <svg
                        class="pointer-events-none size-6 fill-none stroke-current opacity-60"
                        viewBox="0 0 24 24"
                        stroke-width="2"
                        stroke-linecap="round"
                    >
                        <path d="M4 8h16M4 12h16M4 16h16" />
                    </svg>
                </span>
                {way(true)} {way(false)}
            </span>
        </div>
        <DeleteQuestion
            open_routine
            asks
            source=remove
            question=t_string!(i18n, routine.last_question)
        />
    }
}
