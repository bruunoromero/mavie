//! What can be done with one of the owner's notes: a menu as on an iPhone, opened by holding the
//! note or with a button on it.
//!
//! iPhones don't tell a page about a held finger, so [`NoteMenu`] times it. Its touch goes on
//! after the menu opened, and must neither choose something in it nor move the page.

use crate::{
    app::Backend,
    fuel_drafts::Drafts,
    fuel_editor::{self, focus},
    i18n::*,
    page_frame::FRAME_ID,
    page_gestures::PageGestures,
    pages::Pages,
};
use leptos::{
    ev, html,
    portal::Portal,
    prelude::*,
    task::spawn_local,
    wasm_bindgen::{JsCast, closure::Closure},
    web_sys::{Element, Event, HtmlElement, KeyboardEvent, MouseEvent, PointerEvent, TouchEvent},
};
use mavie_rules::{Action, Fuel, FuelEntry, FuelId, Page, Screen};
use std::time::Duration;
use wasm_bindgen_futures::JsFuture;

/// As long as on an iPhone.
const HOLD: Duration = Duration::from_millis(500);
/// A finger never keeps quite still.
const MOVES_BY: f64 = 10.;
/// A finger that comes this soon after the list moved, in ms, only stops it.
const STILL_MOVES: f64 = 100.;
/// By then the browser has made a click out of the finger that opened the menu, if it does.
const CLICKS_WITHIN: Duration = Duration::from_millis(400);
/// How long the word about a copied note stays.
const SAID_FOR: Duration = Duration::from_secs(4);
/// How a note looks once the finger on it is nearly a hold. With reduced motion only the menu
/// tells.
pub const LIFTED: &str = "motion-safe:scale-102";

/// The menu of the list of notes. Only one is open at a time.
#[derive(Clone, Copy)]
pub struct NoteMenu {
    /// The note under a finger that may become a hold.
    held: RwSignal<Option<FuelId>>,
    press: StoredValue<Option<Press>>,
    open: RwSignal<Option<Open>>,
    /// The pages under the menu, out of reach while it is open.
    page: StoredValue<Option<Element>, LocalStorage>,
    /// The note as it looked before, to lie above the rest.
    card: StoredValue<Option<Element>, LocalStorage>,
    /// Whether the finger that opened the menu may still be down, or its click still to come.
    is_opening: StoredValue<bool>,
    scrolled_at: StoredValue<f64>,
    gestures: PageGestures,
}

struct Press {
    from: (f64, f64),
    /// Before the note was lifted.
    place: Place,
    timer: Option<TimeoutHandle>,
}

#[derive(Clone, Copy, PartialEq)]
struct Open {
    id: FuelId,
    place: Place,
    /// Whether a finger lifted the note already.
    is_lifted: bool,
}

/// Where the note is on the screen.
#[derive(Clone, Copy, PartialEq)]
struct Place {
    top: f64,
    left: f64,
    width: f64,
}

impl Place {
    fn of(card: &Element) -> Self {
        let place = card.get_bounding_client_rect();
        Self {
            top: place.top(),
            left: place.left(),
            width: place.width(),
        }
    }
}

impl NoteMenu {
    /// Call it once in the list, whose life it shares.
    pub fn new() -> Self {
        let menu = Self {
            held: RwSignal::new(None),
            press: StoredValue::new(None),
            open: RwSignal::new(None),
            page: StoredValue::new_local(None),
            card: StoredValue::new_local(None),
            is_opening: StoredValue::new(false),
            scrolled_at: StoredValue::new(f64::NEG_INFINITY),
            gestures: expect_context(),
        };
        // On the window, because the note may be drawn anew under the finger.
        // A second finger, wherever it is.
        let second = window_event_listener(ev::pointerdown, move |event| {
            if !event.is_primary() {
                menu.let_go();
            }
        });
        let listeners = [
            second,
            window_event_listener(ev::pointermove, move |event| menu.moved(&event)),
            window_event_listener(ev::pointerup, move |_| menu.released()),
            // Also when the browser takes the finger for scrolling.
            window_event_listener(ev::pointercancel, move |_| menu.released()),
        ];
        let hidden = window_event_listener(ev::visibilitychange, move |_| menu.let_go());
        // It doesn't bubble.
        let scrolled = Closure::<dyn Fn(Event)>::new(move |event: Event| {
            menu.scrolled_at.set_value(event.time_stamp());
            menu.let_go();
        });
        _ = document().add_event_listener_with_callback_and_bool(
            "scroll",
            scrolled.as_ref().unchecked_ref(),
            true,
        );
        let scrolled = StoredValue::new_local(scrolled);
        on_cleanup(move || {
            for listener in listeners {
                listener.remove();
            }
            hidden.remove();
            scrolled.with_value(|scrolled| {
                _ = document().remove_event_listener_with_callback_and_bool(
                    "scroll",
                    scrolled.as_ref().unchecked_ref(),
                    true,
                );
            });
            menu.let_go();
            menu.close();
        });
        menu
    }

    /// Whether the note is under a finger that may become a hold.
    pub fn is_held(self, id: FuelId) -> bool {
        self.held.get() == Some(id)
    }

    /// Whether the note lies above the rest, with its menu.
    pub fn is_open(self, id: FuelId) -> bool {
        self.open
            .with(|open| open.is_some_and(|open| open.id == id))
    }

    /// Call it for a finger that comes down on the card of a note.
    pub fn press(self, event: &PointerEvent, id: FuelId) {
        self.let_go();
        let is_plain = event.is_primary() && event.button() == 0;
        let is_still = event.time_stamp() - self.scrolled_at.get_value() > STILL_MOVES;
        let Some(card) = card_of(event).filter(|_| is_plain && is_still) else {
            return;
        };
        let timer = set_timeout_with_handle(move || self.open_held(id), HOLD);
        self.press.set_value(Some(Press {
            from: (event.client_x().into(), event.client_y().into()),
            place: Place::of(&card),
            timer: timer.ok(),
        }));
        self.held.set(Some(id));
    }

    /// Call it when the browser would open a menu of its own on the card of a note: for the
    /// second button of a mouse, and in some browsers for a finger.
    pub fn ask(self, event: &MouseEvent, id: FuelId) {
        event.prevent_default();
        if card_of(event).is_none() || self.open.with_untracked(Option::is_some) {
            return;
        }
        if self.press.with_value(Option::is_some) {
            self.open_held(id);
        } else {
            self.open(id);
        }
    }

    /// Opens it from the button on the note.
    pub fn open(self, id: FuelId) {
        self.let_go();
        if let Some(card) = document().get_element_by_id(&card_id(id)) {
            self.show(id, Place::of(&card), false);
        }
    }

    fn open_held(self, id: FuelId) {
        let place = self.press.with_value(|press| Some(press.as_ref()?.place));
        // The page may be under way with this finger before it moved too far for a hold.
        if let Some(place) = place.filter(|_| !self.gestures.has_touch()) {
            self.is_opening.set_value(true);
            self.show(id, place, true);
        }
        self.let_go();
    }

    fn show(self, id: FuelId, place: Place, is_lifted: bool) {
        let Some(card) = document().get_element_by_id(&card_id(id)) else {
            return;
        };
        self.card.set_value(copy_of(&card));
        let page = card.closest(&format!("#{FRAME_ID}")).ok().flatten();
        if let Some(page) = &page {
            _ = page.set_attribute("inert", "");
        }
        self.page.set_value(page);
        self.open.set(Some(Open {
            id,
            place,
            is_lifted,
        }));
    }

    fn moved(self, event: &PointerEvent) {
        let is_away = self.press.with_value(|press| {
            press.as_ref().is_some_and(|Press { from: (x, y), .. }| {
                let across = f64::from(event.client_x()) - x;
                let down = f64::from(event.client_y()) - y;
                across.hypot(down) > MOVES_BY
            })
        });
        if is_away {
            self.let_go();
        }
    }

    fn released(self) {
        self.let_go();
        if self.is_opening.get_value() {
            // The list, and so the menu, may be gone by then.
            let is_over = move || _ = self.is_opening.try_set_value(false);
            set_timeout(is_over, CLICKS_WITHIN);
        }
    }

    /// The finger is no hold, or no longer one.
    fn let_go(self) {
        let press = self.press.try_update_value(Option::take).flatten();
        if let Some(press) = press {
            if let Some(timer) = press.timer {
                timer.clear();
            }
            self.held.set(None);
        }
    }

    /// Call it for every move of a finger on the list, so that the one that opened the menu
    /// neither scrolls the list nor moves the page.
    pub fn keep_still(self, event: &TouchEvent) {
        if self.is_opening.get_value() {
            event.stop_propagation();
            if event.cancelable() {
                event.prevent_default();
            }
        }
    }

    /// Call it for every finger that leaves the list, so that the one that opened the menu
    /// taps nothing. The page is still told that it left.
    pub fn end_touch(self, event: &TouchEvent) {
        if self.is_opening.get_value() && event.cancelable() {
            event.prevent_default();
        }
    }

    fn close(self) {
        if self.open.with_untracked(Option::is_none) {
            return;
        }
        if let Some(page) = self.page.try_update_value(Option::take).flatten() {
            _ = page.remove_attribute("inert");
        }
        self.card.set_value(None);
        self.open.set(None);
    }

    /// Closes it where the owner goes on in the list.
    fn close_to_note(self) {
        let id = self.open.with_untracked(|open| open.map(|open| open.id));
        self.close();
        if let Some(button) = id.and_then(|id| document().get_element_by_id(&button_id(id))) {
            focus(button.unchecked_ref());
        }
    }
}

/// For the card of a note.
pub fn card_id(id: FuelId) -> String {
    format!("note-{}", id.0)
}

/// For the button on it that opens the menu.
pub fn button_id(id: FuelId) -> String {
    format!("note-menu-{}", id.0)
}

/// The card that `event` is about, unless it is about one of its buttons.
fn card_of(event: &Event) -> Option<Element> {
    let on = event.target()?.dyn_into::<Element>().ok()?;
    let is_button = on.closest("button").ok()?.is_some();
    let card = event.current_target()?.dyn_into().ok()?;
    (!is_button).then_some(card)
}

/// A picture of the card, without the names that only one thing may have.
fn copy_of(card: &Element) -> Option<Element> {
    let copy: Element = card.clone_node_with_deep(true).ok()?.dyn_into().ok()?;
    _ = copy.remove_attribute("id");
    _ = copy.class_list().remove_1(LIFTED);
    let named = copy.query_selector_all("[id]").ok()?;
    for at in 0..named.length() {
        if let Some(named) = named.get(at) {
            _ = named.unchecked_into::<Element>().remove_attribute("id");
        }
    }
    Some(copy)
}

/// The open menu, over the whole app, and a word when a note was copied. It goes into the
/// [`Dock`](crate::components::Dock), whose top the word stands on.
#[component]
pub fn NoteMenuView(
    menu: NoteMenu,
    backend: Backend,
    drafts: Drafts,
    pages: Pages,
) -> impl IntoView {
    let i18n = use_i18n();
    // Another device may delete it, or a tapped push open another page.
    let fuel = Memo::new(move |_| {
        let id = menu.open.get()?.id;
        backend.screen.with(|screen| note(screen.as_ref()?, id))
    });
    Effect::new(move |_| {
        if menu.open.get().is_some() && (fuel.get().is_none() || pages.current() != Page::Fuel) {
            menu.close();
        }
    });

    // Whether the last copy worked, for as long as it is said.
    let copied = RwSignal::new(None::<bool>);
    let silence = StoredValue::new(None::<TimeoutHandle>);
    let stop = move || {
        if let Some(silence) = silence.try_update_value(Option::take).flatten() {
            silence.clear();
        }
    };
    on_cleanup(stop);
    // The next menu is about something else.
    Effect::new(move |_| {
        if menu.open.get().is_some() {
            stop();
            copied.set(None);
        }
    });
    let say = move |is_copied| {
        stop();
        copied.set(Some(is_copied));
        let end = move || copied.set(None);
        silence.set_value(set_timeout_with_handle(end, SAID_FOR).ok());
    };

    let copy = move |_| {
        let Some(fuel) = fuel.get_untracked() else {
            return;
        };
        // Browsers only allow it during the tap itself.
        let copying = write_to_clipboard(&fuel.text);
        menu.close_to_note();
        spawn_local(async move {
            let is_copied = match copying {
                Some(copying) => JsFuture::from(copying).await.is_ok(),
                None => false,
            };
            // The page may have been closed meanwhile.
            if !copied.is_disposed() {
                say(is_copied);
            }
        });
    };
    let edit = move |_| {
        if let Some(fuel) = fuel.get_untracked() {
            // Straight from the tap, and the focus stays there: the keyboard comes with it.
            fuel_editor::edit(&fuel, drafts, pages);
            menu.close();
        }
    };
    let delete = move |_| {
        let id = fuel.with_untracked(|fuel| fuel.as_ref().map(|fuel| fuel.id));
        // The menu stays while something else is being saved, or the tap would get lost.
        if let Some(id) = id.filter(|_| !backend.busy.get_untracked()) {
            menu.close_to_note();
            backend.act(Action::DeleteFuel(id));
        }
    };
    let is_open = Memo::new(move |_| menu.open.with(Option::is_some));
    let opened_view = move || {
        let open = menu.open.get()?;
        let edit_label = if drafts.unfinished(open.id).is_some() {
            t_string!(i18n, fuel.continue_edit)
        } else {
            t_string!(i18n, fuel.edit)
        };
        Some(view! {
            <Opened menu open>
                <MenuItem label=t_string!(i18n, fuel.copy) on_tap=copy />
                <MenuItem label=edit_label on_tap=edit />
                <MenuItem
                    attr:aria-disabled=move || backend.busy.get().to_string()
                    label=t_string!(i18n, fuel.delete)
                    on_tap=delete
                />
            </Opened>
        })
    };

    view! {
        <div
            role="status"
            class="pointer-events-none absolute inset-x-5 bottom-full mb-3 flex justify-center"
        >
            {move || {
                copied
                    .get()
                    .map(|is_copied| {
                        view! {
                            <p class="animate-rise rounded-card border border-line bg-sheet px-4 py-2.5 text-center font-medium text-balance shadow-lifted">
                                {if is_copied {
                                    t_string!(i18n, fuel.copied)
                                } else {
                                    t_string!(i18n, fuel.not_copied)
                                }}
                            </p>
                        }
                    })
            }}
        </div>
        // Outside the page, which is out of reach meanwhile.
        <Portal>
            <div
                class="pointer-events-none fixed inset-0 z-20 bg-dim transition-opacity"
                class:opacity-0=move || !is_open.get()
            ></div>
            {opened_view}
        </Portal>
    }
}

/// The note above the rest and the menu below it. Both always fit: a note too far down moves
/// up, and one that is too long is cut off.
#[component]
fn Opened(menu: NoteMenu, open: Open, children: Children) -> impl IntoView {
    let i18n = use_i18n();
    let Place { top, left, width } = open.place;
    let px = |length: f64| format!("{length}px");

    let card = NodeRef::<html::Div>::new();
    Effect::new(move |_| {
        if let Some(card) = card.get() {
            if let Some(copy) = menu.card.try_update_value(Option::take).flatten() {
                _ = card.append_child(&copy);
            }
            // From where it was to where there is room for it.
            let from = top - f64::from(card.offset_top());
            _ = HtmlElement::style(&card).set_property("--lift-from", &px(from));
        }
    });
    let items = NodeRef::<html::Div>::new();
    Effect::new(move |_| {
        if let Some(items) = items.get() {
            focus_item(&items, |_, _| 0);
        }
    });

    let on_key = move |event: KeyboardEvent| {
        let Some(items) = items.get_untracked() else {
            return;
        };
        match event.key().as_str() {
            "ArrowDown" => focus_item(&items, |at, count| (at + 1) % count),
            "ArrowUp" => focus_item(&items, |at, count| (at + count - 1) % count),
            "Home" => focus_item(&items, |_, _| 0),
            "End" => focus_item(&items, |_, count| count - 1),
            "Escape" | "Tab" => menu.close_to_note(),
            _ => return,
        }
        event.prevent_default();
    };
    // The click of the finger that opened the menu. A key or VoiceOver makes one without a
    // finger, which is always meant.
    let on_any_click = move |event: MouseEvent| {
        if menu.is_opening.get_value() && event.detail() != 0 {
            event.stop_propagation();
        }
    };

    view! {
        <div
            class="fixed inset-0 z-20 flex touch-none flex-col pb-[max(--spacing(4),env(safe-area-inset-bottom))]"
            on:pointerdown=move |_| menu.is_opening.set_value(false)
            on:click:capture=on_any_click
            on:contextmenu=move |event| event.prevent_default()
            on:keydown=on_key
        >
            // Everything else on the screen.
            <button
                class="absolute inset-0"
                tabindex="-1"
                aria-label=t_string!(i18n, close)
                on:click=move |_| menu.close_to_note()
            ></button>
            // The room above gives way first, and only then the note.
            <div
                class="min-h-[max(--spacing(3),env(safe-area-inset-top))] shrink-99999"
                style:flex-basis=px(top.max(0.))
            ></div>
            <div
                node_ref=card
                class="pointer-events-none relative min-h-0 scale-102 animate-lift overflow-hidden rounded-card shadow-lifted"
                style:margin-left=px(left)
                style:width=px(width)
                style=("--lift-scale", if open.is_lifted { "1.02" } else { "1" })
                aria-hidden="true"
            ></div>
            <div
                class="pointer-events-none relative mt-3 flex shrink-0 justify-end"
                style:margin-left=px(left)
                style:width=px(width)
            >
                <div
                    node_ref=items
                    role="menu"
                    aria-label=t_string!(i18n, fuel.menu)
                    class="pointer-events-auto min-w-52 animate-rise divide-y divide-line overflow-hidden rounded-card border border-line bg-sheet shadow-lifted"
                >
                    {children()}
                </div>
            </div>
        </div>
    }
}

#[component]
fn MenuItem(label: &'static str, on_tap: impl FnMut(MouseEvent) + 'static) -> impl IntoView {
    view! {
        <button
            role="menuitem"
            tabindex="-1"
            class="pressable flex min-h-12.5 w-full items-center px-4 py-2 text-left font-medium -outline-offset-3"
            on:click=on_tap
        >
            {label}
        </button>
    }
}

/// `next` tells which one from the one that has the focus and how many there are.
fn focus_item(items: &Element, next: impl Fn(u32, u32) -> u32) {
    let items = items.children();
    let active = document().active_element();
    let at = (0..items.length()).find(|at| items.item(*at) == active);
    if let Some(item) = items.item(next(at.unwrap_or(0), items.length())) {
        focus(item.unchecked_ref());
    }
}

fn note(screen: &Screen, id: FuelId) -> Option<Fuel> {
    screen.fuel.iter().find_map(|entry| match entry {
        FuelEntry::Note { fuel, .. } if fuel.id == id => Some(fuel.clone()),
        _ => None,
    })
}

/// `None` where the browser doesn't offer it.
fn write_to_clipboard(text: &str) -> Option<js_sys::Promise> {
    let navigator = window().navigator();
    let is_offered =
        js_sys::Reflect::get(&navigator, &"clipboard".into()).is_ok_and(|it| it.is_object());
    is_offered.then(|| navigator.clipboard().write_text(text))
}
