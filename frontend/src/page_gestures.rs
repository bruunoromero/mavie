//! What a finger does with whole pages ([`Drags`]), and the buttons that do the same.

use crate::{drags::Drags, page_layers::Layers, pages::Pages};
use leptos::{ev::TouchEvent, html, prelude::*};

#[derive(Clone, Copy)]
pub struct PageGestures {
    drags: Drags,
    pages: Pages,
}

impl PageGestures {
    /// Call it in the component that shows `frame`, which all pages are in.
    /// `is_away` then tells whether they are away from their place, so that the home is seen.
    pub fn new(
        frame: NodeRef<html::Div>,
        layers: Layers,
        pages: Pages,
        is_away: RwSignal<bool>,
    ) -> Self {
        let close = Callback::new(move |()| pages.close_all());
        let drags = Drags::new(frame, Some(layers), is_away, false.into(), close);
        // It asks for a page, maybe for the very one that is just leaving.
        Effect::new(move |was_tapped: Option<()>| {
            pages.tapped.track();
            if was_tapped.is_some() {
                drags.come_back();
            }
        });
        Self { drags, pages }
    }

    /// For the touches in the frame.
    pub fn drags(self) -> Drags {
        self.drags
    }

    /// Whether a page follows the finger that is down. Then that finger holds nothing in it.
    pub fn has_touch(self) -> bool {
        self.drags.has_touch()
    }

    /// The other way to close the upper page: one tap. It goes back to where that was opened from.
    pub fn close(self) {
        if self.pages.lies_over_home() {
            self.close_all();
        } else {
            self.pages.close();
        }
    }

    /// Goes back to the home from any page, as pulling it down does.
    pub fn close_all(self) {
        self.drags.leave(None);
    }
}
