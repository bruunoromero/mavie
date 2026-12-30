//! What can be done with one of the owner's notes: a menu as on an iPhone, opened by holding the
//! note ([`Hold`]) or with a button on it.

use crate::{
    app::Backend,
    components::QuietAction,
    fuel_drafts::Drafts,
    fuel_editor::{self, focus},
    i18n::*,
    note_hold::{Hold, Place, card_of},
    page_frame::FRAME_ID,
    pages::Pages,
    status_bar::TopEdge,
};
use leptos::{
    html,
    portal::Portal,
    prelude::*,
    task::spawn_local,
    wasm_bindgen::JsCast,
    web_sys::{Element, HtmlElement, KeyboardEvent, MouseEvent, PointerEvent},
};
use mavie_rules::{Action, Fuel, FuelId, Page, Screen};
use std::time::Duration;
use wasm_bindgen_futures::JsFuture;

/// How long a toast above the dock stays after copying or deleting a note.
const SAID_FOR: Duration = Duration::from_secs(5);
/// How a note looks once the finger on it is nearly a hold. With reduced motion only the menu
/// tells.
pub const LIFTED: &str = "motion-safe:scale-lifted";

/// What the toast above the dock says for a moment after an action on a note.
#[derive(Clone, Copy, PartialEq)]
enum Toast {
    Copied(bool),
    Deleted(FuelId),
}

/// The menu of the list of notes. Only one is open at a time.
#[derive(Clone, Copy)]
pub struct NoteMenu {
    pub hold: Hold<FuelId>,
    open: RwSignal<Option<Open>>,
    /// The pages under the menu, out of reach while it is open.
    page: StoredValue<Option<Element>, LocalStorage>,
    /// The note as it looked before, to lie above the rest.
    card: StoredValue<Option<Element>, LocalStorage>,
    edge: TopEdge,
}

#[derive(Clone, Copy, PartialEq)]
struct Open {
    id: FuelId,
    place: Place,
    /// Whether a finger lifted the note already.
    is_lifted: bool,
}

impl NoteMenu {
    /// Call it once in the list, whose life it shares.
    pub fn new() -> Self {
        let menu = Self {
            hold: Hold::new(),
            open: RwSignal::new(None),
            page: StoredValue::new_local(None),
            card: StoredValue::new_local(None),
            edge: expect_context(),
        };
        on_cleanup(move || menu.close());
        menu
    }

    /// Whether the note lies above the rest, with its menu.
    pub fn is_open(self, id: FuelId) -> bool {
        self.open
            .with(|open| open.is_some_and(|open| open.id == id))
    }

    /// Call it for a finger that comes down on the card of a note.
    pub fn press(self, event: &PointerEvent, id: FuelId) {
        self.hold
            .press(event, id, move |place| self.show(id, place, true));
    }

    /// Call it when the browser would open a menu of its own on the card of a note: for the
    /// second button of a mouse, and in some browsers for a finger.
    pub fn ask(self, event: &MouseEvent, id: FuelId) {
        event.prevent_default();
        if card_of(event).is_none() || self.open.with_untracked(Option::is_some) {
            return;
        }
        // The browser times it too, and may be earlier.
        if !self.hold.finish() {
            self.open(id);
        }
    }

    /// Opens it from the button on the note.
    pub fn open(self, id: FuelId) {
        self.hold.let_go();
        if let Some(card) = document().get_element_by_id(&card_id(id)) {
            self.show(id, Place::of(&card), false);
        }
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
        self.edge.is_dimmed.set(true);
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
        self.edge.is_dimmed.set(false);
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

/// The open menu, over the whole app, and a toast when a note was copied or deleted. It goes into
/// the [`Dock`](crate::components::Dock), whose top the toast stands on.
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

    let toast = RwSignal::new(None::<Toast>);
    let pending_delete = StoredValue::new(None::<FuelId>);
    let silence = StoredValue::new(None::<TimeoutHandle>);
    let stop = move || {
        if let Some(silence) = silence.try_update_value(Option::take).flatten() {
            silence.clear();
        }
    };
    on_cleanup(stop);
    let show_toast = move |next| {
        stop();
        toast.set(Some(next));
        let end = move || toast.set(None);
        silence.set_value(set_timeout_with_handle(end, SAID_FOR).ok());
    };
    // The next menu, or leaving the list, clears any toast or pending delete from before.
    Effect::new(move |_| {
        if menu.open.get().is_some() || pages.current() != Page::Fuel {
            stop();
            pending_delete.set_value(None);
            toast.set(None);
        }
    });
    // Show the undo toast once the backend confirms the note moved to deleted_fuel, and hide it
    // if that note is restored.
    Effect::new(move |_| {
        backend.screen.with(|screen| {
            let Some(screen) = screen else {
                return;
            };
            if let Some(id) = pending_delete.get_value() {
                if screen.deleted_fuel.iter().any(|fuel| fuel.id == id) {
                    pending_delete.set_value(None);
                    if menu.open.get_untracked().is_none() && pages.current() == Page::Fuel {
                        show_toast(Toast::Deleted(id));
                    }
                } else if !backend.busy.get_untracked() {
                    pending_delete.set_value(None);
                }
            }
            if let Some(Toast::Deleted(id)) = toast.get_untracked()
                && !screen.deleted_fuel.iter().any(|fuel| fuel.id == id)
            {
                stop();
                toast.set(None);
            }
        });
    });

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
            if !toast.is_disposed() {
                show_toast(Toast::Copied(is_copied));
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
            pending_delete.set_value(Some(id));
            backend.act(Action::DeleteFuel(id));
        }
    };
    let opened_view = move || {
        let open = menu.open.get()?;
        let edit_label = if drafts.unfinished(open.id).is_some() {
            t_string!(i18n, fuel.continue_edit)
        } else {
            t_string!(i18n, fuel.edit)
        };
        Some(view! {
            <div class="pointer-events-none fixed inset-0 z-20 animate-appear bg-dim backdrop-blur-dim"></div>
            <Opened menu open>
                <MenuItem label=t_string!(i18n, fuel.copy) icon=MenuIcon::Copy on_tap=copy />
                <MenuItem label=edit_label icon=MenuIcon::Edit on_tap=edit />
                <MenuItem
                    attr:aria-disabled=move || backend.busy.get().to_string()
                    label=t_string!(i18n, fuel.delete)
                    icon=MenuIcon::Trash
                    is_destructive=true
                    on_tap=delete
                />
            </Opened>
        })
    };

    view! {
        <div class="pointer-events-none absolute inset-x-5 bottom-full mb-3 flex justify-center">
            {move || {
                toast.get().map(|current| match current {
                    Toast::Copied(is_copied) => view! {
                        <p
                            role="status"
                            class="rounded-card border border-line bg-sheet px-4 py-2.5 text-center font-medium text-balance shadow-lifted"
                        >
                            {if is_copied {
                                t_string!(i18n, fuel.copied)
                            } else {
                                t_string!(i18n, fuel.not_copied)
                            }}
                        </p>
                    }
                    .into_any(),
                    Toast::Deleted(id) => view! {
                        <div class="pointer-events-auto flex w-full animate-rise flex-wrap items-center justify-between gap-2 rounded-card border border-line bg-sheet py-1 pr-1.5 pl-4 shadow-lifted">
                            <span role="status" class="min-w-0 font-medium">
                                {t!(i18n, fuel.deleted)}
                            </span>
                            <span class="ml-auto text-tint">
                                <QuietAction
                                    label=t_string!(i18n, fuel.restore)
                                    disabled=backend.busy
                                    on_tap=move |_| {
                                        stop();
                                        toast.set(None);
                                        backend.act(Action::RestoreFuel(id));
                                    }
                                />
                            </span>
                        </div>
                    }
                    .into_any(),
                })
            }}
        </div>
        // Outside the page, which is out of reach meanwhile.
        <Portal>{opened_view}</Portal>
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

    view! {
        <div
            class="fixed inset-0 z-20 flex touch-none flex-col pb-[max(--spacing(4),env(safe-area-inset-bottom))]"
            on:pointerdown=move |_| menu.hold.forget()
            on:click:capture=move |event| menu.hold.stop_click(&event)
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
                class="pointer-events-none relative min-h-0 scale-lifted animate-lift overflow-hidden rounded-group shadow-lifted"
                style:margin-left=px(left)
                style:width=px(width)
                style=("--lift-scale", if open.is_lifted { "var(--scale-lifted)" } else { "1" })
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
                    class="pointer-events-auto min-w-52 max-w-full animate-rise overflow-hidden rounded-card border border-line bg-sheet shadow-lifted"
                >
                    {children()}
                </div>
            </div>
        </div>
    }
}

/// A trailing icon in the note menu, on a square of 24.
#[derive(Clone, Copy)]
enum MenuIcon {
    Copy,
    Edit,
    Trash,
}

#[component]
fn MenuItem(
    label: &'static str,
    icon: MenuIcon,
    #[prop(optional)] is_destructive: bool,
    on_tap: impl FnMut(MouseEvent) + 'static,
) -> impl IntoView {
    let class = if is_destructive {
        "pressable-row flex min-h-12.5 w-full items-center justify-between gap-4 border-t-4 border-line px-4 py-2 text-left font-medium text-destructive first:rounded-t-card last:rounded-b-card -outline-offset-3"
    } else {
        "pressable-row flex min-h-12.5 w-full items-center justify-between gap-4 border-t border-line px-4 py-2 text-left font-medium first:rounded-t-card first:border-t-0 last:rounded-b-card -outline-offset-3"
    };
    let lines = match icon {
        MenuIcon::Copy => {
            "M11 9h7a2 2 0 0 1 2 2v7a2 2 0 0 1-2 2h-7a2 2 0 0 1-2-2v-7a2 2 0 0 1 2-2z\
             M6 15a2 2 0 0 1-2-2V6a2 2 0 0 1 2-2h7a2 2 0 0 1 2 2"
        }
        MenuIcon::Edit => "M16.5 4.5a2.12 2.12 0 0 1 3 3L8 19l-4 1 1-4zM14.5 6.5l3 3",
        MenuIcon::Trash => {
            "M4 6h16M9 6V4a1 1 0 0 1 1-1h4a1 1 0 0 1 1 1v2\
             M6 6l1 13a2 2 0 0 0 2 2h6a2 2 0 0 0 2-2l1-13M10 11v6M14 11v6"
        }
    };
    view! {
        <button role="menuitem" tabindex="-1" class=class on:click=on_tap>
            <span>{label}</span>
            <svg
                class="size-5 shrink-0 fill-none stroke-current"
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
    screen.fuel.iter().find(|note| note.id == id).cloned()
}

/// `None` where the browser doesn't offer it.
fn write_to_clipboard(text: &str) -> Option<js_sys::Promise> {
    let navigator = window().navigator();
    let is_offered =
        js_sys::Reflect::get(&navigator, &"clipboard".into()).is_ok_and(|it| it.is_object());
    is_offered.then(|| navigator.clipboard().write_text(text))
}
