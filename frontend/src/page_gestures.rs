//! What a finger does with whole pages. All of them together are pulled down, which leads home, and
//! an inner one is swiped back from the left edge. Both follow the finger, and then leave or spring
//! back.
//!
//! A touch does one thing until every finger is up. Which one is decided when it has moved
//! [`DECIDES_AT`], and never again: iPhones don't let a page take over from a scroll that has
//! begun, and a list that reaches its top must not start to pull the page.

use crate::{
    motion::wants_stillness,
    page_layers::{Layers, place_both, slide_both_back, stop_both},
    page_motion::{Axis, FLICK, SETTLES_IN, once_there, place, slide, stop, time_for},
    pages::Pages,
};
use leptos::{
    ev, html,
    prelude::*,
    wasm_bindgen::{JsCast, closure::Closure},
    web_sys::{Element, HtmlElement, HtmlInputElement, HtmlTextAreaElement, TouchEvent},
};

/// In pixels. iPhones begin to scroll at about 10, without waiting for the page, which has to take
/// the touch before. But a touch that it has taken taps nothing any more, and no finger holds quite
/// still for a tap.
const DECIDES_AT: f64 = 6.;
/// Where nothing scrolls, there is time for as much as an iPhone allows a tap.
const DECIDES_IN_HEADER_AT: f64 = 10.;

/// How far from the left edge a swipe back begins, in pixels. A little more than an iPhone's own.
const EDGE: f64 = 30.;

/// The speed of a finger is that of its last moments, in milliseconds, so that one that rested
/// before it let go has none.
const SPEED_OVER: f64 = 100.;
const FLICKED_AT_LEAST: f64 = 24.;
/// A finger that goes back this fast wants the page to stay, however far away it is.
const GOING_BACK: f64 = -0.1;

#[derive(Clone, Copy)]
pub struct PageGestures {
    /// What all pages are in.
    frame: NodeRef<html::Div>,
    layers: Layers,
    pages: Pages,
    touch: StoredValue<Touch>,
    /// What came under the finger first, and its listener.
    target: StoredValue<Option<(Element, Listener)>, LocalStorage>,
    /// Whether everything is on its way out. It closes once it is out of sight.
    is_leaving: StoredValue<bool>,
}

type Listener = Closure<dyn Fn(TouchEvent)>;

#[derive(Clone, Default)]
enum Touch {
    /// There is none, or it isn't the pages'.
    #[default]
    NotOurs,
    /// It may still become anything. Holds where it began.
    Undecided { x: f64, y: f64, decides_at: f64 },
    /// Down is a pull, and across a swipe back.
    Drag(Drag),
}

#[derive(Clone)]
struct Drag {
    axis: Axis,
    /// Where the finger would be with the page in its place.
    from: f64,
    /// Let go beyond this, the page leaves.
    leaves_at: f64,
    /// Where the finger was in its last moments, and when, the newest last.
    path: Vec<(f64, f64)>,
}

impl Drag {
    fn follow(&mut self, at: f64, now: f64) {
        self.path.retain(|(_, when)| now - when <= SPEED_OVER);
        self.path.push((at, now));
    }

    /// How far away the page is. It never goes past its place.
    fn offset(&self) -> f64 {
        let last = self.path.last();
        last.map_or(0., |(at, _)| at - self.from).max(0.)
    }

    /// How fast the finger was when it let go. Away from the page's place is positive.
    fn speed(&self, now: f64) -> f64 {
        let lately = self.path.iter().find(|(_, when)| now - when <= SPEED_OVER);
        match (lately, self.path.last()) {
            (Some((from, began)), Some((to, ended))) if ended > began => {
                (to - from) / (ended - began)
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

impl PageGestures {
    /// Call it in the component that shows `frame`, and give it every touch there.
    pub fn new(frame: NodeRef<html::Div>, layers: Layers, pages: Pages) -> Self {
        let gestures = Self {
            frame,
            layers,
            pages,
            touch: StoredValue::new(Touch::NotOurs),
            target: StoredValue::new_local(None),
            is_leaving: StoredValue::new(false),
        };
        let hidden = window_event_listener(ev::visibilitychange, move |_| {
            if document().hidden() {
                gestures.give_up();
            }
        });
        // A second finger, also on what the page has uncovered.
        let second = window_event_listener(ev::touchstart, move |event| {
            if only_finger(&event).is_none() {
                gestures.give_up();
            }
        });
        // It asks for a page, maybe for the very one that is just leaving.
        Effect::new(move |was_tapped: Option<()>| {
            pages.tapped.track();
            if was_tapped.is_some() {
                gestures.give_up();
                gestures.come_back();
            }
        });
        on_cleanup(move || {
            hidden.remove();
            second.remove();
            gestures.forget_target();
        });
        gestures
    }

    /// Whether a page follows the finger that is down. Then that finger holds nothing in it.
    pub fn has_touch(self) -> bool {
        self.touch
            .with_value(|touch| matches!(touch, Touch::Drag(_)))
    }

    /// Leaves the finger that is down alone from now on. Something in the page that takes it for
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
            let is_in_header = target.closest("header").is_ok_and(|it| it.is_some());
            let decides_at = if is_in_header {
                DECIDES_IN_HEADER_AT
            } else {
                DECIDES_AT
            };
            self.touch.set_value(Touch::Undecided { x, y, decides_at });
            self.follow_target(target);
        }
    }

    /// What is under the finger may be drawn anew meanwhile, such as by a new screen. The browser
    /// goes on telling only what was there first, which the page doesn't hear of any more.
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
            Touch::Undecided {
                x: from_x,
                y: from_y,
                decides_at,
            } => {
                let (across, down) = (x - from_x, y - from_y);
                if across.abs().max(down.abs()) < decides_at {
                    return;
                }
                let is_swipe = across > down.abs() && from_x < EDGE && self.layers.may_go_back();
                let is_pull = down > across.abs() && self.may_pull(event);
                if !event.cancelable() || !(is_swipe || is_pull) {
                    self.touch.set_value(Touch::NotOurs);
                    return;
                }
                event.prevent_default();
                let (axis, offset, leaves_at) = if is_swipe {
                    let width = f64::from(frame.offset_width());
                    (Axis::Across, stop_both(&frame), width / 2.)
                } else {
                    let height = f64::from(frame.offset_height());
                    (Axis::Down, stop(&frame, Axis::Down), height / 3.)
                };
                let mut drag = Drag {
                    axis,
                    from: axis.of(x, y) - offset,
                    leaves_at,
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
                match drag.axis {
                    Axis::Down => place(&frame, Axis::Down, drag.offset()),
                    Axis::Across => place_both(&frame, drag.offset()),
                }
                self.touch.set_value(Touch::Drag(drag));
            }
        }
    }

    pub fn ended(self, event: &TouchEvent) {
        if let Touch::Drag(drag) = self.touch.get_value() {
            let speed = drag.speed(event.time_stamp());
            match drag.axis {
                axis if !drag.leaves(speed) => self.spring_back(axis, speed),
                Axis::Down => self.leave(speed),
                Axis::Across => {
                    self.layers.was_let_go(speed);
                    self.pages.close();
                }
            }
        }
        self.touch.set_value(Touch::NotOurs);
    }

    /// The other way to close the upper page: one tap. It goes back to where that was opened from.
    pub fn close(self) {
        if self.pages.lies_over_home() {
            self.leave(0.);
        } else {
            self.pages.close();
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

    /// Slides everything down, at first as fast as the finger did, and then closes it. Nothing in
    /// the page can be tapped meanwhile.
    fn leave(self, speed: f64) {
        let Some(frame) = self.frame.get_untracked() else {
            return;
        };
        leave_field(&frame);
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
        slide(&frame, Axis::Down, lasts, speed * lasts / left, to);
        self.is_leaving.set_value(true);
        let close = move || {
            // Unless it came back, or is gone already.
            if self.is_leaving.try_get_value() == Some(true) {
                self.pages.close_all();
            }
        };
        set_timeout(close, once_there(lasts));
    }

    fn come_back(self) {
        if self.is_leaving.get_value()
            && let Some(frame) = self.frame.get_untracked()
        {
            self.is_leaving.set_value(false);
            frame.set_inert(false);
            self.spring_back(Axis::Down, 0.);
        }
    }

    fn spring_back(self, axis: Axis, speed: f64) {
        if let Some(frame) = self.frame.get_untracked() {
            let offset = match axis {
                Axis::Down => stop(&frame, axis),
                Axis::Across => stop_both(&frame),
            };
            // At least so fast that it seems to be pulled back.
            let start = (-speed * SETTLES_IN / offset.max(1.)).max(1.5);
            match axis {
                Axis::Down => slide(&frame, axis, SETTLES_IN, start, None),
                Axis::Across => slide_both_back(&frame, start),
            }
        }
    }
}

/// What a touch does after it began.
const AFTER_START: [&str; 3] = ["touchmove", "touchend", "touchcancel"];

/// What was typed into a field of the settings is saved once the field is left, and a finger on
/// something else doesn't do that on an iPhone. Nor does it leave a field in a page that closes.
pub fn leave_field(page: &HtmlElement) {
    if let Some(field) = document().active_element()
        && page.contains(Some(&field))
    {
        _ = field.unchecked_into::<HtmlElement>().blur();
    }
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
