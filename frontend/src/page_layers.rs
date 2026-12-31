//! Which pages are seen, one over the other, and how an inner one comes and goes: from the right,
//! over the page that it was opened from, which moves along a little.
//!
//! An inner page opens and closes at once, whatever did it. Only the picture of the page that was
//! left stays until it is out of sight, so that nothing can stop half open. When all pages leave
//! together, they close only once they are out of sight (`Drags::leave`), with nothing in
//! them within reach until then.

use crate::{
    motion::wants_stillness,
    page_motion::{Axis, SETTLES_IN, once_there, place, slide, start_at, stop, time_for},
    pages::Pages,
};
use leptos::{
    prelude::*,
    wasm_bindgen::JsCast,
    web_sys::{Element, HtmlElement},
};
use mavie_rules::Page;

/// How far the page below moves along, as a part of its width.
const ALONG: f64 = 0.3;

/// One page in the frame.
#[derive(Clone, Copy, PartialEq)]
pub struct Layer {
    pub page: Page,
    /// Whether it was opened from another page, and leads back there.
    pub is_inner: bool,
    /// Whether it slides in, rather than being there at once.
    slides_in: bool,
    /// Another one each time the page is opened.
    pub id: u32,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Role {
    Top,
    /// Out of reach, under another one.
    Below,
    /// Closed, or replaced.
    Gone,
}

#[derive(Clone, Default, PartialEq)]
struct Stack {
    /// The lowest first.
    open: Vec<Layer>,
    /// The one that was closed last, on its way out.
    leaving: Option<Layer>,
    /// How fast the finger that closed it was, if one did.
    speed: Option<f64>,
    next_id: u32,
}

#[derive(Clone, Copy)]
pub struct Layers {
    pages: Pages,
    stack: Memo<Stack>,
    /// The id of the last one that is out of sight by now.
    out_of_sight: RwSignal<Option<u32>>,
    /// How fast the finger was that is about to close a page.
    speed: StoredValue<Option<f64>>,
}

impl Layers {
    pub fn new(pages: Pages) -> Self {
        let out_of_sight = RwSignal::new(None);
        let speed = StoredValue::new(None);
        let stack = Memo::new(move |old: Option<&Stack>| {
            let pages = pages.stack();
            let Some(old) = old else {
                return Stack::default().followed_by(&pages, None);
            };
            let mut stack = old.followed_by(&pages, speed.get_value());
            speed.set_value(None);
            let out_of_sight = out_of_sight.get();
            stack.leaving = stack.leaving.filter(|it| Some(it.id) != out_of_sight);
            stack
        });
        Self {
            pages,
            stack,
            out_of_sight,
            speed,
        }
    }

    /// All that is seen, the lowest first.
    pub fn seen(self) -> Vec<Layer> {
        let Stack { open, leaving, .. } = self.stack.get();
        open.into_iter().chain(leaving).collect()
    }

    pub fn role(self, layer: Layer) -> Role {
        self.stack.with(|Stack { open, .. }| {
            if open.last() == Some(&layer) {
                Role::Top
            } else if open.contains(&layer) {
                Role::Below
            } else {
                Role::Gone
            }
        })
    }

    /// Whether a finger can take the upper page back now.
    pub fn may_go_back(self) -> bool {
        self.stack
            .with_untracked(|stack| stack.open.len() > 1 && stack.leaving.is_none())
    }

    /// Closes the upper page, at first as fast as the finger was that let it go.
    pub fn go_back(self, speed: f64) {
        self.speed.set_value(Some(speed));
        self.pages.close();
    }

    /// Moves the page of `layer` to where its new role belongs.
    pub fn change(self, layer: Layer, page: &HtmlElement, was: Option<Role>, is: Role) {
        let width = f64::from(page.offset_width());
        match (was, is) {
            (None, Role::Top) if layer.slides_in => start_at(page, Axis::Across, width),
            (None, Role::Below) => return start_at(page, Axis::Across, -ALONG * width),
            (None, _) => return,
            _ => {}
        }
        // Both pages take as long and move alike, only not as far.
        let (to, at, share) = match is {
            Role::Top if was == Some(Role::Below) => (None, 0., ALONG),
            Role::Top => (None, 0., 1.),
            Role::Below => (Some(along()), -ALONG * width, ALONG),
            Role::Gone => (Some("100%".to_owned()), width, 1.),
        };
        let left = ((at - stop(page, Axis::Across)).abs() / share).max(1.);
        let speed = self.stack.with_untracked(|stack| stack.speed);
        let lasts = time_for(left, speed);
        // Never slow at first, or it would seem to hesitate.
        let start = (speed.unwrap_or(0.) * lasts / left).max(2.);
        slide(page, Axis::Across, lasts, start, to.as_deref());
        if is == Role::Gone {
            // The frame may be gone by then.
            let end = move || _ = self.out_of_sight.try_set(Some(layer.id));
            set_timeout(end, once_there(lasts));
        }
    }
}

impl Stack {
    fn followed_by(&self, pages: &[Page], speed: Option<f64>) -> Self {
        let both = self.open.iter().zip(pages);
        let same = both
            .take_while(|(layer, page)| layer.page == **page)
            .count();
        let has_opened = same > 0 && same == self.open.len();
        let has_closed = same > 0 && same == pages.len() && same < self.open.len();
        let mut open = self.open[..same].to_vec();
        let mut next_id = self.next_id;
        for (at, page) in pages.iter().enumerate().skip(same) {
            open.push(Layer {
                page: *page,
                is_inner: at > 0,
                slides_in: has_opened && !wants_stillness(),
                id: next_id,
            });
            next_id += 1;
        }
        let leaving = match self.open.last() {
            Some(last) if has_closed && !wants_stillness() => Some(*last),
            _ if open == self.open => self.leaving,
            _ => None,
        };
        Self {
            open,
            leaving,
            speed,
            next_id,
        }
    }
}

fn along() -> String {
    format!("{}%", -100. * ALONG)
}

/// The two pages in `frame` that a finger moves, the upper one first.
fn upper_two(frame: &Element) -> Option<(HtmlElement, HtmlElement)> {
    let top = frame.last_element_child()?;
    let below = top.previous_element_sibling()?;
    Some((top.unchecked_into(), below.unchecked_into()))
}

/// Stops both, and tells how far the upper one is on its way out.
pub fn stop_both(frame: &Element) -> f64 {
    let Some((top, below)) = upper_two(frame) else {
        return 0.;
    };
    stop(&below, Axis::Across);
    stop(&top, Axis::Across)
}

/// Puts the upper one there, and the one below where it is then.
pub fn place_both(frame: &Element, offset: f64) {
    if let Some((top, below)) = upper_two(frame) {
        let left = f64::from(top.offset_width()) - offset;
        place(&top, Axis::Across, offset);
        place(&below, Axis::Across, -ALONG * left);
    }
}

/// Puts both back, after [`stop_both`].
pub fn slide_both_back(frame: &Element, start: f64) {
    if let Some((top, below)) = upper_two(frame) {
        slide(&top, Axis::Across, SETTLES_IN, start, None);
        slide(&below, Axis::Across, SETTLES_IN, start, Some(&along()));
    }
}
