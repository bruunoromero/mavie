//! Rows of the settings that hold a value to change in place: a time, a number, one of a few, or
//! on and off.
//! Each change is saved at once. If it doesn't go together with the rest, Mavie says so below it.

use crate::{
    app::Backend,
    clock::{clock_time, now},
    components::{ActionPair, QuietAction},
    i18n::*,
    pages::leave_field,
};
use jiff::civil::{Date, Time};
use leptos::{ev::KeyboardEvent, html, prelude::*};
use leptos_i18n::I18nContext;
use mavie_rules::{
    Action, Clash, Conflict, DayChange, PlannedDay, Routine, RoutineChange, RoutineId, Screen,
    Setting, Settings, Weekday,
};

/// What can conflict with the rest, and then gets an answer below its field.
#[derive(Clone, Copy, PartialEq)]
pub enum Wish {
    Set(Setting),
    Day(Date, DayChange),
}

impl From<Setting> for Wish {
    fn from(setting: Setting) -> Self {
        Self::Set(setting)
    }
}

impl Wish {
    fn of(action: &Action) -> Option<Self> {
        match action {
            Action::Set(setting) => Some(Self::Set(*setting)),
            Action::SetDay { day, to } => Some(Self::Day(*day, *to)),
            _ => None,
        }
    }

    pub fn action(self) -> Action {
        match self {
            Self::Set(setting) => Action::Set(setting),
            Self::Day(day, to) => Action::SetDay { day, to },
        }
    }

    pub fn time(self) -> Option<Time> {
        match self {
            Self::Set(setting) => setting.time(),
            Self::Day(_, DayChange::At(at)) => Some(at),
            Self::Day(..) => None,
        }
    }

    pub fn conflict(self, screen: &Screen) -> Option<Conflict<Self>> {
        match self {
            Self::Set(setting) => {
                let Conflict { clash, instead } = screen.conflict(setting, &now())?;
                let instead = instead.map(Self::Set);
                Some(Conflict { clash, instead })
            }
            Self::Day(day, _) => {
                let Conflict { clash, instead } = screen.day_conflict(day, self.time()?, &now())?;
                let instead = instead.map(|at| Self::Day(day, DayChange::At(at)));
                Some(Conflict { clash, instead })
            }
        }
    }

    /// Whether both change the same thing, whatever to.
    fn is_about_same(self, other: Self) -> bool {
        match (self, other) {
            (Self::Set(it), Self::Set(other)) => it.is_about_same(other),
            (Self::Day(day, _), Self::Day(other, _)) => day == other,
            _ => false,
        }
    }
}

/// What the owner wants to change. It outlives the page, whose last field is left as it closes.
#[derive(Clone, Copy)]
pub struct Changes {
    backend: Backend,
    /// One request runs at a time, and none of these may get lost meanwhile.
    waiting: RwSignal<Vec<Action>>,
    /// The one that runs, until its answer is in.
    sent: RwSignal<Option<Action>>,
    /// The last one that couldn't be, as long as it stands.
    conflict: RwSignal<Option<(Wish, Conflict<Wish>)>>,
    /// What the owner wanted last, unless they left it.
    latest: StoredValue<Option<Wish>>,
    /// Whether a field holds something that they typed and didn't leave yet.
    is_typed: RwSignal<bool>,
    /// Whether the field for the day back from a Vacation holds an uncommitted or invalid date.
    is_day_open: RwSignal<bool>,
    /// When the owner last tapped to go on in the welcome, whose steps each have their own button.
    pub last_step: StoredValue<f64>,
}

impl Changes {
    /// Call it once: it keeps saving for as long as the app lives.
    pub fn new(backend: Backend) -> Self {
        let changes = Self {
            backend,
            waiting: RwSignal::new(Vec::new()),
            sent: RwSignal::new(None),
            conflict: RwSignal::new(None),
            latest: StoredValue::new(None),
            is_typed: RwSignal::new(false),
            is_day_open: RwSignal::new(false),
            last_step: StoredValue::new(0.),
        };
        Effect::new(move |_| {
            let is_waiting = changes.waiting.with(|waiting| !waiting.is_empty());
            if backend.busy.get() {
                return;
            }
            let is_lost = |sent: &Action| {
                let screen = backend.screen;
                screen.with_untracked(|it| it.as_ref().is_none_or(|it| it.lacks(sent, &now())))
            };
            let was_sent = changes.sent.try_update(Option::take).flatten();
            if was_sent.is_some_and(|sent| is_lost(&sent)) {
                changes.stay();
            }
            if is_waiting {
                changes.save_next();
            }
        });
        changes
    }

    pub fn want(self, wish: impl Into<Wish>) {
        let wish = wish.into();
        self.latest.set_value(Some(wish));
        // What Mavie says about one weekday stays while the field of another is left for it.
        let is_of_week = |it: Wish| matches!(it, Wish::Set(Setting::Weekday { .. }));
        self.conflict.update(|conflict| {
            *conflict = conflict.take().filter(|(other, _)| {
                is_of_week(wish) && is_of_week(*other) && !wish.is_about_same(*other)
            });
        });
        self.want_action(wish.action());
    }

    /// Something that can't conflict, which may follow one right away.
    pub fn want_action(self, action: Action) {
        self.waiting.update(|waiting| waiting.push(action));
    }

    /// Quick taps on the same Routine wait together.
    pub fn change_routine(self, before: Routine, after: Routine) {
        self.waiting.update(|waiting| match waiting.last_mut() {
            Some(Action::WriteRoutine(last)) if last.after == before => last.after = after,
            _ => waiting.push(Action::WriteRoutine(RoutineChange {
                before: Some(before),
                after,
            })),
        });
    }

    /// What the owner last wanted of a setting, also while that isn't saved yet. Otherwise a second
    /// quick tap would want the same as the first. `of` reads it from a setting that is about it.
    pub fn wanted<T: PartialEq + Send + Sync + 'static>(
        self,
        of: impl Fn(Setting) -> Option<T> + Send + Sync + 'static,
        saved: impl Fn(&Settings) -> T + Send + Sync + 'static,
    ) -> Memo<Option<T>> {
        Memo::new(move |_| {
            let of = |action: &Action| match action {
                Action::Set(setting) => of(*setting),
                _ => None,
            };
            let wanted = self.unsaved(of);
            let screen = self.backend.screen;
            let saved = screen.with(|screen| Some(saved(&screen.as_ref()?.settings)));
            wanted.or(saved)
        })
    }

    /// One of the days that the owner can change, as they want it.
    pub fn wanted_day(self, day: Date) -> Memo<Option<PlannedDay>> {
        Memo::new(move |_| {
            let of = |action: &Action| match action {
                Action::SetDay { day: of, to } if *of == day => Some(*to),
                _ => None,
            };
            let wanted = self.unsaved(of);
            let saved = self.saved_day(day)?;
            Some(wanted.map_or(saved, |to| saved.with(to)))
        })
    }

    /// The same as it is saved.
    pub fn saved_day(self, day: Date) -> Option<PlannedDay> {
        self.backend.screen.with(|screen| {
            let days = screen.as_ref()?.coming_days();
            days.iter().find(|it| it.day == day).copied()
        })
    }

    /// A Routine as the owner wants it, with what isn't saved yet. `None` once it is gone.
    pub fn routine(self, id: RoutineId) -> Option<Routine> {
        let wanted = |action: &Action| match action {
            Action::WriteRoutine(change) if change.after.id == id => {
                Some(Some(change.after.clone()))
            }
            Action::DeleteRoutine(routine) if routine.id == id => Some(None),
            _ => None,
        };
        let wanted = self.unsaved(wanted);
        let saved = self
            .backend
            .screen
            .with(|screen| screen.as_ref()?.routine(id).cloned());
        wanted.unwrap_or(saved)
    }

    /// The newest time that the owner gave a weekday, if it isn't saved yet.
    pub fn unsaved_time(self, weekday: Weekday) -> Option<Time> {
        self.unsaved(|action| match action {
            Action::Set(Setting::Weekday { weekday: of, at }) if *of == weekday => *at,
            _ => None,
        })
    }

    /// Whether something about the same as `wish` isn't saved yet, or couldn't be.
    fn is_open(self, wish: Wish) -> bool {
        let is_about_same = |it: &Wish| it.is_about_same(wish);
        self.in_conflict().as_ref().is_some_and(is_about_same)
            || self
                .unsaved(|action| Wish::of(action).filter(is_about_same))
                .is_some()
    }

    /// The newest of what waits or was sent that `of` finds something in.
    fn unsaved<T>(self, of: impl Fn(&Action) -> Option<T>) -> Option<T> {
        let waiting = self.waiting.with(|it| it.iter().rev().find_map(&of));
        let sent = self.sent.with(|sent| of(sent.as_ref()?));
        waiting.or(sent)
    }

    /// Whether a field holds something that isn't left yet.
    pub fn set_typed(self, is_typed: bool) {
        self.is_typed.set(is_typed);
    }

    /// Tells whether the field for the day back holds another one than what is saved.
    pub fn set_day_open(self, is_open: bool) {
        self.is_day_open.set(is_open);
    }

    /// Whether it does.
    pub fn is_day_open(self) -> bool {
        self.is_day_open.get_untracked()
    }

    fn save_next(self) {
        // Without a screen something went wrong, and says so. The owner sees what is saved.
        if self.backend.screen.with_untracked(Option::is_none) {
            self.waiting.set(Vec::new());
            return;
        }
        let take_next =
            |waiting: &mut Vec<Action>| (!waiting.is_empty()).then(|| waiting.remove(0));
        let Some(next) = self.waiting.try_update(take_next).flatten() else {
            return;
        };
        let screen = self.backend.screen;
        let conflict = Wish::of(&next).and_then(|wish| {
            let conflict = screen.with_untracked(|it| wish.conflict(it.as_ref()?))?;
            Some((wish, conflict))
        });
        if conflict.is_some() {
            self.conflict.set(conflict);
            self.stay();
        } else {
            self.sent.set(Some(next.clone()));
            self.backend.act(next);
        }
    }

    /// Nothing that accepts all of them goes on after an answer that couldn't be, or wasn't saved.
    fn stay(self) {
        let is_step = |it: &Action| {
            matches!(
                it,
                Action::Welcome(_) | Action::EndWelcome | Action::ConfirmWeek
            )
        };
        self.waiting
            .update(|waiting| waiting.retain(|it| !is_step(it)));
    }

    /// Whether a request runs. A tap meanwhile isn't lost.
    pub fn is_busy(self) -> Signal<bool> {
        self.backend.busy.into()
    }

    /// Whether Mavie waits for an answer about something that can't be.
    pub fn has_conflict(self) -> bool {
        self.conflict.with(Option::is_some)
    }

    /// What that is about.
    pub fn in_conflict(self) -> Option<Wish> {
        self.conflict.with(|it| Some(it.as_ref()?.0))
    }

    /// Forgets what couldn't be. Call it when the page opens or closes.
    pub fn leave(self) {
        self.latest.set_value(None);
        self.conflict.set(None);
        self.is_typed.set(false);
    }

    /// Whether a reload would lose what the owner typed or wants, or what Mavie asks about it.
    pub fn is_unfinished(self) -> bool {
        let is_waiting = self.waiting.with(|waiting| !waiting.is_empty());
        // All of them, so that each is followed.
        let has_conflict = self.has_conflict();
        self.is_typed.get() | self.is_day_open.get() | is_waiting | has_conflict
    }

    /// What couldn't be, if it is about the same as `about`, whose value doesn't matter.
    fn conflict_about(self, about: Wish) -> Memo<Option<(Wish, Conflict<Wish>)>> {
        Memo::new(move |_| {
            let conflict = self.conflict.get();
            conflict.filter(|(wanted, _)| wanted.is_about_same(about))
        })
    }

    /// What is saved, by what `read` makes of the settings. It stays the same until that changes,
    /// so a screen that is loaded again never touches a field.
    pub fn saved<T: Clone + PartialEq + Send + Sync + 'static>(
        self,
        read: impl Fn(&Settings) -> T + Send + Sync + 'static,
    ) -> Memo<Option<T>> {
        let screen = self.backend.screen;
        Memo::new(move |_| screen.with(|screen| Some(read(&screen.as_ref()?.settings))))
    }
}

/// Borderless compact capsule for native iOS date and time pickers.
pub const COMPACT_FIELD: &str =
    "min-h-11 min-w-0 rounded-full bg-sheet px-3.5 tabular-nums outline-offset-0";

/// Compact numeric text input inside a settings row.
const NUMBER_FIELD: &str =
    "min-h-11 w-22 min-w-0 rounded-full bg-sheet px-3.5 text-right tabular-nums outline-offset-0";

/// Borderless native `<select>` styled as an iOS Settings pop-up button with room for its chevron.
pub const POPUP_SELECT: &str = "popup-select min-h-11 min-w-0 max-w-full appearance-none rounded-full bg-transparent py-1 pr-6 pl-2 text-right opacity-80 outline-offset-0";

/// Trailing up/down chevron for iOS pop-up buttons (`<select>`).
#[component]
pub fn PopUpChevron() -> impl IntoView {
    view! {
        <svg
            class="pointer-events-none absolute top-1/2 right-0.5 size-4 -translate-y-1/2 fill-none stroke-current opacity-60"
            viewBox="0 0 24 24"
            stroke-width="2.2"
            stroke-linecap="round"
            stroke-linejoin="round"
            aria-hidden="true"
        >
            <path d="M8 9l4-4 4 4M8 15l4 4 4-4" />
        </svg>
    }
}

/// What Mavie says below a field if it can't be what the owner wants. `reset` puts back what is
/// saved, and `place` takes the focus.
fn objection_to(
    i18n: I18nContext<Locale>,
    // Tells which conflicts are about this field. Its value doesn't matter.
    about: Wish,
    changes: Changes,
    place: NodeRef<html::Div>,
    reset: impl Fn() + Copy + Send + 'static,
) -> impl Fn() -> Option<AnyView> + Copy + Send + 'static {
    let conflict = changes.conflict_about(about);
    // What couldn't be must not stay in the field as if it were saved, also when the owner simply
    // goes on with another one.
    Effect::new(move |had_conflict| {
        let has_conflict = conflict.with(Option::is_some);
        let latest = changes.latest.get_value();
        let is_replaced = latest.is_some_and(|latest| latest.is_about_same(about));
        if had_conflict == Some(true) && !has_conflict && !is_replaced {
            reset();
        }
        has_conflict
    });
    move || {
        let (wanted, conflict) = conflict.get()?;
        let leave = move || changes.leave();
        let take = move |instead| changes.want(instead);
        Some(objection(i18n, wanted, conflict, place, leave, take))
    }
}

/// Why it can't be, with one tap to take what works and one to leave it.
pub fn objection(
    i18n: I18nContext<Locale>,
    wanted: Wish,
    conflict: Conflict<Wish>,
    // The buttons go away under the finger, and the focus with them, which goes here.
    place: NodeRef<html::Div>,
    leave: impl Fn() + Send + 'static,
    take: impl Fn(Wish) + Send + 'static,
) -> AnyView {
    let Conflict { clash, instead } = conflict;
    let answered = move || {
        if let Some(place) = place.get_untracked() {
            _ = place.focus();
        }
    };
    let instead_of_it = match instead {
        Some(instead) => how_about(i18n, instead),
        None => t_string!(i18n, conflict.fine_as_it_is).to_owned(),
    };
    let on_leave = move |_| {
        answered();
        leave();
    };
    let leave = view! { <QuietAction label=t_string!(i18n, conflict.leave) on_tap=on_leave /> };
    let answers = match instead {
        Some(instead) => {
            let on_take = move |_| {
                answered();
                take(instead);
            };
            view! {
                <ActionPair>
                    {leave} <QuietAction label=t_string!(i18n, conflict.take) on_tap=on_take />
                </ActionPair>
            }
            .into_any()
        }
        None => leave.into_any(),
    };
    view! {
        <p class="pt-1 text-pretty">{reason(i18n, wanted, clash)} " " {instead_of_it}</p>
        <div class="mt-2 grid pb-1.5">{answers}</div>
    }
    .into_any()
}

/// A name and its field, which carries that name too: a `select` would add all its choices to it.
/// Below them is what Mavie says if it can't be. `reset` puts back what is saved.
#[component]
fn Field(
    label: &'static str,
    /// Tells which conflicts are about this field. Its value doesn't matter.
    #[prop(into)]
    about: Wish,
    changes: Changes,
    reset: impl Fn() + Copy + Send + 'static,
    #[prop(default = None)] trailing: Option<AnyView>,
    children: Children,
) -> impl IntoView {
    let place = NodeRef::<html::Div>::new();
    let explanation = objection_to(use_i18n(), about, changes, place, reset);
    view! {
        <FieldRow label place explanation trailing>
            {children()}
        </FieldRow>
    }
}

/// A name and its field, and below them what Mavie says about it, if anything.
#[component]
pub fn FieldRow(
    label: impl IntoView + 'static,
    /// Where the focus goes when an answer to that goes away under the finger.
    place: NodeRef<html::Div>,
    explanation: impl Fn() -> Option<AnyView> + Send + 'static,
    #[prop(default = None)] trailing: Option<AnyView>,
    children: Children,
) -> impl IntoView {
    view! {
        <div node_ref=place tabindex="-1" class="list-row outline-none">
            <div class="flex min-h-11 flex-wrap items-center justify-between gap-x-2 gap-y-1">
                // The field ends where the row does, also below its name once the text is large.
                <label class="flex min-h-11 min-w-0 grow flex-wrap items-center justify-between gap-x-3 gap-y-1 *:last:ml-auto">
                    <span class="font-medium wrap-anywhere">{label}</span>
                    {children()}
                </label>
                {trailing}
            </div>
            <div role="alert">{explanation}</div>
        </div>
    }
}

fn reason(i18n: I18nContext<Locale>, wanted: Wish, clash: Clash) -> String {
    let time = wanted.time().map(clock_time).unwrap_or_default();
    let words = match clash {
        Clash::OutOfRange => {
            let (least, most) = Settings::bottle_sizes().into_inner();
            return t_string!(i18n, conflict.out_of_range, least, most);
        }
        Clash::StillSilent => return t_string!(i18n, conflict.still_silent, time),
        Clash::SilentAgain => return t_string!(i18n, conflict.silent_again, time),
        Clash::CallsTooEarly if matches!(wanted, Wish::Set(Setting::FirstNudge(_))) => {
            t_string!(i18n, conflict.first_nudge)
        }
        Clash::CallsTooEarly => t_string!(i18n, conflict.calls_too_early),
        Clash::CallsTooSoon => t_string!(i18n, conflict.calls_too_soon),
        Clash::CallsTooLate => t_string!(i18n, conflict.calls_too_late),
        Clash::LastDay => t_string!(i18n, conflict.last_day),
        Clash::Past => t_string!(i18n, conflict.past),
        Clash::WaterOutOfOrder => t_string!(i18n, conflict.water_out_of_order),
        Clash::MealsTooSoon => t_string!(i18n, conflict.meals_too_soon),
        Clash::HoldsUpMeals => t_string!(i18n, conflict.holds_up_meals),
        Clash::LeavesOutNight => t_string!(i18n, conflict.leaves_out_night),
        Clash::Silences => t_string!(i18n, conflict.silences),
    };
    words.to_owned()
}

fn how_about(i18n: I18nContext<Locale>, instead: Wish) -> String {
    if let Some(time) = instead.time() {
        return t_string!(i18n, conflict.how_about_time, time = clock_time(time));
    }
    match instead {
        Wish::Set(Setting::FirstNudge(minutes)) => {
            t_string!(i18n, conflict.how_about_minutes, minutes)
        }
        Wish::Set(Setting::BottleMl(ml)) => t_string!(i18n, conflict.how_about_ml, ml),
        // The others offer only what works.
        _ => String::new(),
    }
}

/// Puts back what is saved.
fn show_saved<T: Copy + Send + Sync + 'static>(
    field: NodeRef<html::Input>,
    saved: Memo<Option<T>>,
    show: fn(T) -> String,
) {
    if let Some(field) = field.get_untracked() {
        field.set_value(&saved.get_untracked().map(show).unwrap_or_default());
    }
}

/// What is typed into, saved once the owner leaves it: an iPhone's own wheel for a time tells each
/// step on the way as a change. `parse` gives `None` for what makes no sense, and then the saved
/// value comes back.
#[component]
fn TypedInput<T: PartialEq + Copy + Send + Sync + 'static>(
    field: NodeRef<html::Input>,
    #[prop(into)] label: String,
    kind: &'static str,
    #[prop(optional)] is_numeric: bool,
    /// Whether the owner is at it.
    is_editing: RwSignal<bool>,
    changes: Changes,
    saved: Memo<Option<T>>,
    show: fn(T) -> String,
    parse: fn(&str) -> Option<T>,
    wish: impl Fn(T) -> Wish + Copy + Send + 'static,
) -> impl IntoView {
    // It isn't left yet, so what another device saves meanwhile must not take its place.
    let is_typed = StoredValue::new(false);
    Effect::new(move |_| {
        saved.track();
        if !is_typed.get_value() {
            show_saved(field, saved, show);
        }
    });
    let save = move |event| {
        // Pages leave their field before they go (`leave_field`). Should one ever not, Chromium
        // still tells the field, but only once the rest is gone.
        _ = is_editing.try_set(false);
        let was_typed = is_typed.try_update_value(std::mem::take) == Some(true);
        changes.is_typed.set(false);
        let before = saved.try_get_untracked().flatten();
        match parse(&event_target_value(&event)) {
            Some(value) if Some(value) != before => changes.want(wish(value)),
            // Going back to what is saved counts too.
            Some(value) => {
                if was_typed && untrack(|| changes.is_open(wish(value))) {
                    changes.want(wish(value));
                }
            }
            None => show_saved(field, saved, show),
        }
    };
    let on_key = move |event: KeyboardEvent| {
        if event.key() == "Enter"
            && let Some(field) = field.get_untracked()
        {
            _ = field.blur();
        }
    };
    view! {
        <input
            node_ref=field
            class=if is_numeric { NUMBER_FIELD } else { COMPACT_FIELD }
            type=kind
            aria-label=label
            inputmode=is_numeric.then_some("numeric")
            autocomplete="off"
            prop:value=saved.get_untracked().map(show).unwrap_or_default()
            on:focus=move |_| is_editing.set(true)
            on:input=move |_| {
                is_editing.set(true);
                is_typed.set_value(true);
                changes.is_typed.set(true);
            }
            on:blur=save
            on:keydown=on_key
        />
    }
}

fn parse_time(text: &str) -> Option<Time> {
    text.parse().ok()
}

#[component]
pub fn TimeField(
    label: &'static str,
    changes: Changes,
    saved: Memo<Option<Time>>,
    setting: impl Fn(Time) -> Setting + Copy + Send + 'static,
) -> impl IntoView {
    let field = NodeRef::new();
    let is_editing = RwSignal::new(false);
    let wish = move |at| Wish::Set(setting(at));
    let reset = move || show_saved(field, saved, clock_time);
    view! {
        <Field label about=wish(Time::midnight()) changes reset>
            <TypedInput
                field
                label
                kind="time"
                is_editing
                changes
                saved
                show=clock_time
                parse=parse_time
                wish
            />
        </Field>
    }
}

/// A day with its time and the switch that it depends on, or that it is free.
#[component]
pub fn DayField(
    name: String,
    /// As the owner wants it, which may not be saved yet.
    wanted: Memo<Option<Time>>,
    saved: Memo<Option<Time>>,
    wish: impl Fn(Time) -> Wish + Copy + Send + Sync + 'static,
    changes: Changes,
    on_switch: impl Fn() + Copy + Send + 'static,
    /// Below the name.
    #[prop(default = None)]
    note: Option<AnyView>,
    /// Where the focus goes when something goes away under the finger.
    place: NodeRef<html::Div>,
) -> impl IntoView {
    let i18n = use_i18n();
    let field = NodeRef::new();
    let is_editing = RwSignal::new(false);
    // Switched on again, it has its time at once.
    let shown = Memo::new(move |_| saved.get().or(wanted.get()));
    let is_on = Memo::new(move |_| wanted.get().is_some());
    let reset = move || show_saved(field, shown, clock_time);
    let explanation = objection_to(i18n, wish(Time::midnight()), changes, place, reset);
    let in_words = day_with_time(i18n, name.clone(), wanted);
    let label = StoredValue::new(name.clone());
    let on_toggle = move |_| {
        // What was typed there comes first.
        leave_field();
        on_switch();
    };
    view! {
        <div
            node_ref=place
            tabindex="-1"
            role="group"
            aria-label=in_words
            class="list-row outline-none"
        >
            <div class="flex min-h-11 flex-wrap items-center gap-x-3">
                // The time stands below the name once the text is large, and then the switch too.
                <div class="flex min-w-0 grow basis-28 flex-wrap items-center justify-between gap-x-3 gap-y-1 *:last:ml-auto">
                    <div class="min-w-0">
                        <span class="font-medium wrap-anywhere" aria-hidden="true">
                            {name.clone()}
                        </span>
                        {note}
                    </div>
                    <Show
                        when=move || is_on.get()
                        fallback=move || {
                            view! { <span class="opacity-80">{t_string!(i18n, days.free)}</span> }
                        }
                    >
                        <TypedInput
                            field
                            label=label.get_value()
                            kind="time"
                            is_editing
                            changes
                            saved=shown
                            show=clock_time
                            parse=parse_time
                            wish
                        />
                    </Show>
                </div>
                <div class="ml-auto">
                    <Switch label=name is_on disabled=changes.is_busy() on_toggle />
                </div>
            </div>
            <div role="alert">{explanation}</div>
        </div>
    }
}

/// Such as "Segunda, 18:00", for VoiceOver.
pub fn day_with_time(
    i18n: I18nContext<Locale>,
    name: String,
    time: Memo<Option<Time>>,
) -> impl Fn() -> String + Clone + Send + Sync + 'static {
    move || match time.get() {
        Some(at) => format!("{name}, {}", clock_time(at)),
        None => format!("{name}, {}", t_string!(i18n, days.free)),
    }
}

/// With an "OK", because the phone's keyboard for numbers has no key to leave it.
#[component]
pub fn NumberField(
    label: &'static str,
    unit: &'static str,
    changes: Changes,
    saved: Memo<Option<u16>>,
    setting: impl Fn(u16) -> Setting + Copy + Send + 'static,
) -> impl IntoView {
    let i18n = use_i18n();
    let field = NodeRef::<html::Input>::new();
    let is_editing = RwSignal::new(false);
    let show = |number: u16| number.to_string();
    let parse = |text: &str| text.trim().parse().ok();
    let wish = move |number| Wish::Set(setting(number));
    let reset = move || show_saved(field, saved, show);
    let confirm = move |_| {
        if let Some(field) = field.get_untracked() {
            _ = field.blur();
        }
    };
    // Placed outside `<label>` so the label stays tied only to `<input>` and tapping OK blurs it.
    let trailing = view! {
        <Show when=move || is_editing.get()>
            <button
                type="button"
                class="pressable min-h-11 min-w-11 rounded-full bg-sheet px-2.5 text-small font-semibold text-tint"
                on:mousedown=move |event| event.prevent_default()
                on:click=confirm
            >
                {t_string!(i18n, targets.confirm)}
            </button>
        </Show>
    };
    let trailing = Some(trailing.into_any());
    view! {
        <Field label about=wish(0) changes reset trailing>
            <span class="flex items-center gap-2">
                <TypedInput
                    field
                    label
                    kind="text"
                    is_numeric=true
                    is_editing
                    changes
                    saved
                    show
                    parse
                    wish
                />
                {unit}
            </span>
        </Field>
    }
}

/// One of a few values, each with its words, styled as an iOS pop-up button.
#[component]
pub fn PickField<T: PartialEq + Copy + Send + Sync + 'static>(
    label: &'static str,
    changes: Changes,
    saved: Memo<Option<T>>,
    /// At least one.
    choices: Vec<(T, String)>,
    setting: impl Fn(T) -> Setting + Copy + Send + 'static,
) -> impl IntoView {
    let field = NodeRef::<html::Select>::new();
    let (values, words): (Vec<_>, Vec<_>) = choices.into_iter().unzip();
    let about = setting(values[0]);
    // The page knows each by its place.
    let values = StoredValue::new(values);
    let place = move || {
        let saved = saved.get()?;
        values.with_value(|values| values.iter().position(|value| *value == saved))
    };
    let reset = move || {
        if let (Some(field), Some(place)) = (field.get_untracked(), untrack(place)) {
            field.set_value(&place.to_string());
        }
    };
    let pick = move |event| {
        let place = event_target_value(&event).parse::<usize>();
        let value = place.map(|place| values.with_value(|values| values.get(place).copied()));
        if let Ok(Some(value)) = value {
            changes.want(setting(value));
        }
    };
    let choices = words.into_iter().enumerate().map(move |(number, words)| {
        view! {
            <option value=number.to_string() prop:selected=move || place() == Some(number)>
                {words}
            </option>
        }
    });
    view! {
        <Field label about changes reset>
            <span class="relative inline-flex min-w-0 max-w-full items-center">
                <select
                    node_ref=field
                    class=POPUP_SELECT
                    aria-label=label
                    on:change=pick
                >
                    {choices.collect_view()}
                </select>
                <PopUpChevron />
            </span>
        </Field>
    }
}

/// A settings row with a switch. Only the switch itself toggles.
#[component]
pub fn SwitchRow(
    label: &'static str,
    #[prop(into)] is_on: Signal<bool>,
    #[prop(into)] disabled: Signal<bool>,
    on_toggle: impl FnMut(leptos::ev::MouseEvent) + 'static,
) -> impl IntoView {
    view! {
        <div class="list-row flex items-center justify-between gap-x-3">
            <span class="font-medium wrap-anywhere" aria-hidden="true">{label}</span>
            <Switch label is_on disabled on_toggle />
        </div>
    }
}

/// A native-proportioned iOS switch control.
#[component]
fn Switch(
    #[prop(into)] label: String,
    #[prop(into)] is_on: Signal<bool>,
    #[prop(into)] disabled: Signal<bool>,
    on_toggle: impl FnMut(leptos::ev::MouseEvent) + 'static,
) -> impl IntoView {
    let track = move || {
        if is_on.get() {
            "relative block h-7 w-16 rounded-full bg-switch-on transition-colors duration-quick"
        } else {
            "relative block h-7 w-16 rounded-full bg-switch-off transition-colors duration-quick"
        }
    };
    let thumb = move || {
        if is_on.get() {
            "absolute top-0.5 left-0.5 block h-6 w-9.75 translate-x-5.25 rounded-full bg-switch-thumb shadow-thumb transition-transform duration-quick"
        } else {
            "absolute top-0.5 left-0.5 block h-6 w-9.75 translate-x-0 rounded-full bg-switch-thumb shadow-thumb transition-transform duration-quick"
        }
    };
    view! {
        <button
            class="pressable grid min-h-11 min-w-16 shrink-0 place-items-center rounded-full aria-disabled:opacity-60 aria-disabled:delay-300"
            role="switch"
            aria-label=label
            aria-checked=move || is_on.get().to_string()
            aria-disabled=move || disabled.get().to_string()
            on:click=on_toggle
        >
            <span class=track>
                <span class=thumb />
            </span>
        </button>
    }
}
