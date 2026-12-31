//! What a finger does with whole pages and half sheets. Either is pulled down: all pages together,
//! which leads home, or the sheet. An inner page is also swiped back from the left edge. All of it
//! follows the finger, and then leaves or springs back.
//!
//! A touch does one thing until every finger is up. Which one is decided when it has moved
//! [`DECIDES_AT`], and never again: iPhones don't let a page take over from a scroll that has
//! begun, and a list that reaches its top must not start to pull what it is in.
//!
//! An iPhone asks the page only once, with the first move, whether it may scroll. So where a move
//! may become a gesture, the app takes the touch right then. In WebKit's source that also costs
//! the tap: from the next event on its touch recognizer counts as the one that won. So a finger
//! that lifts before anything moved is a tap that the app makes itself ([`Touch::is_tap`]). The
//! focus and the keyboard follow it as usual, because WebKit counts every touch event as the
//! user's.

use crate::{
    motion::wants_stillness,
    page_layers::{Layers, place_both, slide_both_back, stop_both},
    page_motion::{Axis, FLICK, SETTLES_IN, once_there, place, rest, slide, stop, time_for},
    pages::leave_field,
};
use leptos::{
    ev, html,
    prelude::*,
    wasm_bindgen::{JsCast, closure::Closure},
    web_sys::{Element, HtmlElement, HtmlInputElement, HtmlTextAreaElement, TouchEvent},
};

/// In pixels. No finger holds quite still for a tap or a hold.
const DECIDES_AT: f64 = 10.;
/// Only the browser's own tap opens the phone's way to pick a time or a choice. So a touch on a
/// field is taken late, but before an iPhone begins to scroll, at about 10.
const TAKES_FIELD_AT: f64 = 6.;
/// As long as WebKit gives a tap, in milliseconds.
const TAPS_WITHIN: f64 = 750.;

/// How far from the left edge a swipe back begins, in pixels. A little more than an iPhone's own.
const EDGE: f64 = 30.;

/// The speed of a finger is that of its last moments, in milliseconds, so that one that rested
/// before it let go has none.
const SPEED_OVER: f64 = 100.;
const FLICKED_AT_LEAST: f64 = 24.;
/// A finger that goes back this fast wants the page to stay, however far away it is.
const GOING_BACK: f64 = -0.1;

#[derive(Clone, Copy)]
pub struct Drags {
    /// What is pulled down.
    frame: NodeRef<html::Div>,
    /// The pages in it, if it has any to swipe back.
    layers: Option<Layers>,
    /// Whether it stays when it is let go to leave. What `close` then does may ask why.
    stays: Signal<bool>,
    /// What closing it is, once it is out of sight or, if it stays, back in its place.
    close: Callback<()>,
    touch: StoredValue<Touch>,
    /// What came under the finger first, and its listener.
    target: StoredValue<Option<(Element, Listener)>, LocalStorage>,
    /// Whether it is on its way out. It closes once it is out of sight.
    is_leaving: RwSignal<bool>,
    /// Whether it is away from its place, so that more of what is behind it is seen.
    is_away: RwSignal<bool>,
}

type Listener = Closure<dyn Fn(TouchEvent)>;

#[derive(Clone, Default)]
enum Touch {
    /// There is none, or it isn't ours.
    #[default]
    NotOurs,
    /// It may still become anything.
    Undecided(Start),
    /// Down is a pull, and across a swipe back.
    Drag(Drag),
}

#[derive(Clone)]
struct Start {
    x: f64,
    y: f64,
    at: f64,
    on: Element,
    /// How far it goes before the browser has to be kept from scrolling. `None` where nothing
    /// scrolls.
    takes_at: Option<f64>,
    /// Whether the browser was. Then it doesn't tap either, and on an iPhone asks no more.
    is_taken: bool,
}

#[derive(Clone)]
struct Drag {
    axis: Axis,
    /// Where the finger would be with what it moves in its place.
    from: f64,
    /// Let go beyond this, it leaves.
    leaves_at: f64,
    /// The last moments of the finger, the newest last.
    path: Vec<Moment>,
}

#[derive(Clone, Copy)]
struct Moment {
    /// Where the finger was, along the axis.
    place: f64,
    time: f64,
}

/// What a finger moves along each axis: all of it, or an inner page with the one below.
impl Axis {
    /// Stops it, and tells how far from its place it is.
    fn stop_in(self, frame: &HtmlElement) -> f64 {
        match self {
            Self::Down => stop(frame, self),
            Self::Across => stop_both(frame),
        }
    }

    fn place_in(self, frame: &HtmlElement, offset: f64) {
        match self {
            Self::Down => place(frame, self, offset),
            Self::Across => place_both(frame, offset),
        }
    }

    fn slide_back_in(self, frame: &HtmlElement, start: f64) {
        match self {
            Self::Down => slide(frame, self, SETTLES_IN, start, None),
            Self::Across => slide_both_back(frame, start),
        }
    }

    /// Let go beyond this, it leaves.
    fn leaves_at_in(self, frame: &HtmlElement) -> f64 {
        match self {
            Self::Down => f64::from(frame.offset_height()) / 3.,
            Self::Across => f64::from(frame.offset_width()) / 2.,
        }
    }
}

impl Start {
    /// Whether the finger only tapped, and the browser won't do it any more.
    fn is_tap(&self, now: f64) -> bool {
        self.is_taken && now - self.at <= TAPS_WITHIN
    }

    fn tap(&self) {
        // It may have been drawn anew, or be gone.
        if self.on.is_connected()
            && let Ok(Some(button)) = self.on.closest("button, a")
        {
            button.unchecked_into::<HtmlElement>().click();
        }
    }
}

impl Drag {
    fn follow(&mut self, at: f64, now: f64) {
        self.path.retain(|moment| now - moment.time <= SPEED_OVER);
        self.path.push(Moment {
            place: at,
            time: now,
        });
    }

    /// How far away what it moves is. It never goes past its place.
    fn offset(&self) -> f64 {
        let last = self.path.last();
        last.map_or(0., |last| last.place - self.from).max(0.)
    }

    /// How fast the finger was when it let go. Away from its place is positive.
    fn speed(&self, now: f64) -> f64 {
        let mut lately = self.path.iter();
        let first = lately.find(|moment| now - moment.time <= SPEED_OVER);
        match (first, self.path.last()) {
            (Some(first), Some(last)) if last.time > first.time => {
                (last.place - first.place) / (last.time - first.time)
            }
            _ => 0.,
        }
    }

    fn leaves(&self, speed: f64) -> bool {
        let offset = self.offset();
        let is_far = offset + speed * SPEED_OVER > self.leaves_at;
        let is_flick = speed > FLICK && offset >= FLICKED_AT_LEAST;
        speed > GOING_BACK && (is_far || is_flick)
    }
}

impl Drags {
    /// Call it in the component that shows `frame`, and give it every touch there.
    /// `is_away` then tells whether it is away from its place.
    pub fn new(
        frame: NodeRef<html::Div>,
        layers: Option<Layers>,
        is_away: RwSignal<bool>,
        stays: Signal<bool>,
        close: Callback<()>,
    ) -> Self {
        let drags = Self {
            frame,
            layers,
            stays,
            close,
            touch: StoredValue::new(Touch::NotOurs),
            target: StoredValue::new_local(None),
            is_leaving: RwSignal::new(false),
            is_away,
        };
        let hidden = window_event_listener(ev::visibilitychange, move |_| {
            if document().hidden() {
                drags.give_up();
            }
        });
        // A second finger, also on what was uncovered.
        let second = window_event_listener(ev::touchstart, move |event| {
            if only_finger(&event).is_none() {
                drags.give_up();
            }
        });
        on_cleanup(move || {
            hidden.remove();
            second.remove();
            drags.forget_target();
            is_away.set(false);
        });
        drags
    }

    /// Whether it follows the finger that is down. Then that finger holds nothing in it.
    pub fn has_touch(self) -> bool {
        self.touch
            .with_value(|touch| matches!(touch, Touch::Drag(_)))
    }

    /// Whether it is on its way out.
    pub fn is_leaving(self) -> bool {
        self.is_leaving.get()
    }

    /// Leaves the finger that is down alone from now on. Something in it that takes it for
    /// itself can also keep its `touchmove` from getting here.
    pub fn give_up(self) {
        if let Touch::Drag(drag) = self.touch.get_value() {
            self.spring_back(drag.axis, 0.);
        }
        self.touch.set_value(Touch::NotOurs);
    }

    /// Call it when pages open or close, which moves them. A swipe was about those from before.
    pub fn forget_swipe(self) {
        let is_swipe =
            |touch: &Touch| matches!(touch, Touch::Drag(drag) if drag.axis == Axis::Across);
        if self.touch.with_value(is_swipe) {
            self.touch.set_value(Touch::NotOurs);
        }
    }

    pub fn began(self, event: &TouchEvent) {
        self.give_up();
        self.forget_target();
        if let Some((x, y)) = only_finger(event)
            && let Some(target) = target_of(event)
        {
            let is_in = |what| target.closest(what).is_ok_and(|it| it.is_some());
            let takes_at = if is_in("header, [data-bar]") {
                None
            } else if is_in("label, input, select, textarea") {
                Some(TAKES_FIELD_AT)
            } else {
                Some(0.)
            };
            self.touch.set_value(Touch::Undecided(Start {
                x,
                y,
                at: event.time_stamp(),
                on: target.clone(),
                takes_at,
                is_taken: false,
            }));
            self.follow_target(target);
        }
    }

    /// What is under the finger may be drawn anew meanwhile, such as by a new screen. The browser
    /// goes on telling only what was there first, and nothing around it hears of that any more.
    fn follow_target(self, target: Element) {
        let first = target.clone();
        let listener = Listener::new(move |event: TouchEvent| {
            if first.is_connected() {
                return;
            }
            match event.type_().as_str() {
                "touchmove" => self.moved(&event),
                "touchend" => self.ended(&event),
                _ => self.give_up(),
            }
        });
        for moment in AFTER_START {
            let listener = listener.as_ref().unchecked_ref();
            _ = target.add_event_listener_with_callback(moment, listener);
        }
        self.target.set_value(Some((target, listener)));
    }

    fn forget_target(self) {
        let followed = self.target.try_update_value(Option::take).flatten();
        if let Some((target, listener)) = followed {
            for moment in AFTER_START {
                let listener = listener.as_ref().unchecked_ref();
                _ = target.remove_event_listener_with_callback(moment, listener);
            }
        }
    }

    /// Its listener must not be passive. One on an element isn't, unless it says so.
    pub fn moved(self, event: &TouchEvent) {
        let (Some((x, y)), Some(frame)) = (only_finger(event), self.frame.get_untracked()) else {
            return;
        };
        match self.touch.get_value() {
            Touch::NotOurs => {}
            Touch::Undecided(mut start) => {
                let (across, down) = (x - start.x, y - start.y);
                let distance = across.abs().max(down.abs());
                let axis = if across > down.abs() && start.x < EDGE && self.may_go_back() {
                    Some(Axis::Across)
                } else if down > across.abs() && self.may_pull(event) {
                    Some(Axis::Down)
                } else {
                    None
                };
                // The browser is scrolling already.
                let is_lost = !event.cancelable() && !start.is_taken;
                if is_lost || (axis.is_none() && distance >= DECIDES_AT) {
                    self.touch.set_value(Touch::NotOurs);
                    return;
                }
                let is_due = start.takes_at.is_some_and(|at| distance >= at);
                if start.is_taken || (axis.is_some() && (is_due || distance >= DECIDES_AT)) {
                    event.prevent_default();
                    start.is_taken = true;
                }
                let Some(axis) = axis.filter(|_| distance >= DECIDES_AT) else {
                    self.touch.set_value(Touch::Undecided(start));
                    return;
                };
                if axis == Axis::Down {
                    self.is_away.set(true);
                }
                let mut drag = Drag {
                    axis,
                    from: axis.of(x, y) - axis.stop_in(&frame),
                    leaves_at: axis.leaves_at_in(&frame),
                    path: Vec::new(),
                };
                drag.follow(axis.of(x, y), event.time_stamp());
                self.touch.set_value(Touch::Drag(drag));
            }
            Touch::Drag(mut drag) => {
                // Once is enough on an iPhone, which then calls the rest not cancelable.
                if event.cancelable() {
                    event.prevent_default();
                }
                drag.follow(drag.axis.of(x, y), event.time_stamp());
                drag.axis.place_in(&frame, drag.offset());
                self.touch.set_value(Touch::Drag(drag));
            }
        }
    }

    pub fn ended(self, event: &TouchEvent) {
        // Before a tap, which may open another page.
        let touch = self.touch.get_value();
        self.touch.set_value(Touch::NotOurs);
        match touch {
            Touch::NotOurs => {}
            Touch::Undecided(start) => {
                if start.is_tap(event.time_stamp()) {
                    // Should the browser tap after all.
                    event.prevent_default();
                    start.tap();
                }
            }
            Touch::Drag(drag) => {
                let speed = drag.speed(event.time_stamp());
                match drag.axis {
                    axis if !drag.leaves(speed) => self.spring_back(axis, speed),
                    Axis::Down if self.stays.get_untracked() => {
                        self.spring_back(Axis::Down, speed);
                        set_timeout(move || self.close_in_place(), once_there(settles_in()));
                    }
                    Axis::Down => self.leave(Some(speed)),
                    Axis::Across => {
                        if let Some(layers) = self.layers {
                            layers.go_back(speed);
                        }
                    }
                }
            }
        }
    }

    fn may_go_back(self) -> bool {
        self.layers.is_some_and(Layers::may_go_back)
    }

    /// Unless it is gone, or a finger moves it again, which then decides anew.
    fn close_in_place(self) {
        let is_still = |touch: &Touch| !matches!(touch, Touch::Drag(_));
        if self.touch.try_with_value(is_still) == Some(true) {
            self.touch.set_value(Touch::NotOurs);
            // What asks comes out of a button in it, and a busy phone may still be moving that.
            if let Some(frame) = self.frame.get_untracked() {
                rest(&frame);
            }
            self.close.run(());
        }
    }

    /// Not where the finger scrolls something, or moves the cursor in what is written.
    fn may_pull(self, event: &TouchEvent) -> bool {
        let frame = self.frame.get_untracked();
        let mut at = target_of(event);
        while let Some(element) = at {
            // An iPhone's list is above its top while it bounces.
            if element.scroll_top() > 0 || has_text(&element) {
                return false;
            }
            if frame
                .as_deref()
                .is_some_and(|frame| frame.is_same_node(Some(&element)))
            {
                break;
            }
            at = element.parent_element();
        }
        true
    }

    /// Slides everything down, at first as fast as the finger did if there was one, and then closes
    /// it. Nothing in it can be tapped meanwhile.
    pub fn leave(self, speed: Option<f64>) {
        let Some(frame) = self.frame.get_untracked() else {
            return;
        };
        // Now rather than once it is out of sight: the keyboard goes down with it.
        leave_field();
        frame.set_inert(true);
        let height = f64::from(frame.offset_height());
        let left = (height - stop(&frame, Axis::Down)).max(1.);
        let lasts = if wants_stillness() {
            0.
        } else {
            time_for(left, speed)
        };
        // A little further than its height, because its shadow is seen too.
        let to = Some("calc(100% + 2rem)");
        let start = speed.unwrap_or(0.) * lasts / left;
        slide(&frame, Axis::Down, lasts, start, to);
        self.is_leaving.set(true);
        self.is_away.set(true);
        let close = move || {
            // Unless it came back, or is gone already.
            if self.is_leaving.try_get_untracked() != Some(true) {
                return;
            }
            // A new screen may have begun to load meanwhile, and nothing closes then.
            if self.stays.get_untracked() {
                self.come_back();
            } else {
                self.close.run(());
            }
        };
        set_timeout(close, once_there(lasts));
    }

    /// Should it be wanted again while it leaves.
    pub fn come_back(self) {
        self.give_up();
        if self.is_leaving.get_untracked()
            && let Some(frame) = self.frame.get_untracked()
        {
            self.is_leaving.set(false);
            frame.set_inert(false);
            self.spring_back(Axis::Down, 0.);
        }
    }

    fn spring_back(self, axis: Axis, speed: f64) {
        if let Some(frame) = self.frame.get_untracked() {
            let offset = axis.stop_in(&frame);
            // At least so fast that it seems to be pulled back.
            let start = (-speed * SETTLES_IN / offset.max(1.)).max(1.5);
            axis.slide_back_in(&frame, start);
            let settle = move || {
                let is_pulled =
                    |touch: &Touch| matches!(touch, Touch::Drag(drag) if drag.axis == Axis::Down);
                let is_away = self.touch.try_with_value(is_pulled) != Some(false)
                    || self.is_leaving.try_get_untracked() != Some(false);
                if !is_away {
                    self.is_away.set(false);
                }
            };
            set_timeout(settle, once_there(settles_in()));
        }
    }
}

/// What a touch does after it began.
const AFTER_START: [&str; 3] = ["touchmove", "touchend", "touchcancel"];

/// How long springing back takes, in milliseconds.
fn settles_in() -> f64 {
    if wants_stillness() { 0. } else { SETTLES_IN }
}

fn target_of(event: &TouchEvent) -> Option<Element> {
    event.target()?.dyn_into().ok()
}

/// Where the finger is, if there is just one.
fn only_finger(event: &TouchEvent) -> Option<(f64, f64)> {
    let touches = event.touches();
    let finger = touches.item(0).filter(|_| touches.length() == 1)?;
    Some((finger.client_x().into(), finger.client_y().into()))
}

/// Whether it is a field with text to select. The one for a time has none.
fn has_text(element: &Element) -> bool {
    if let Some(area) = element.dyn_ref::<HtmlTextAreaElement>() {
        return !area.value().is_empty();
    }
    let input = element.dyn_ref::<HtmlInputElement>();
    input.is_some_and(|input| input.type_() == "text" && !input.value().is_empty())
}
