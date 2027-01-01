//! Rows of the settings that hold a value to change in place: a time, a number, one of a few, or
//! on and off.
//! Each change is saved at once. If it doesn't go together with the rest, Mavie says so below it.

use crate::{
    app::Backend,
    clock::now,
    components::{ActionPair, QuietAction},
    i18n::*,
    slots::clock_time,
};
use jiff::civil::Time;
use leptos::{ev::KeyboardEvent, html, prelude::*};
use leptos_i18n::I18nContext;
use mavie_rules::{Action, Clash, Conflict, Routine, RoutineChange, RoutineId, Setting, Settings};

/// What the owner wants to change. It outlives the page, whose last field is left as it closes.
#[derive(Clone, Copy)]
pub struct Changes {
    backend: Backend,
    /// One request runs at a time, and none of these may get lost meanwhile.
    waiting: RwSignal<Vec<Action>>,
    /// The one that runs, until its answer is in.
    sent: RwSignal<Option<Action>>,
    /// The last one that couldn't be, as long as it stands.
    conflict: RwSignal<Option<(Setting, Conflict)>>,
    /// What the owner wanted last, unless they left it.
    latest: StoredValue<Option<Setting>>,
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

    pub fn want(self, setting: Setting) {
        self.latest.set_value(Some(setting));
        self.conflict.set(None);
        self.want_action(Action::Set(setting));
    }

    /// Something else than a setting, which may follow one right away.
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
            let waiting = self
                .waiting
                .with(|waiting| waiting.iter().rev().find_map(of));
            let sent = self.sent.with(|sent| of(sent.as_ref()?));
            let screen = self.backend.screen;
            let saved = screen.with(|screen| Some(saved(&screen.as_ref()?.settings)));
            waiting.or(sent).or(saved)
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
        let waiting = self
            .waiting
            .with(|waiting| waiting.iter().rev().find_map(wanted));
        let sent = self.sent.with(|sent| wanted(sent.as_ref()?));
        let saved = self
            .backend
            .screen
            .with(|screen| screen.as_ref()?.routine(id).cloned());
        waiting.or(sent).unwrap_or(saved)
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
        let Some(settings) = self.settings_now() else {
            self.waiting.set(Vec::new());
            return;
        };
        let take_next =
            |waiting: &mut Vec<Action>| (!waiting.is_empty()).then(|| waiting.remove(0));
        let Some(next) = self.waiting.try_update(take_next).flatten() else {
            return;
        };
        match next {
            Action::Set(setting) if let Some(conflict) = settings.conflict(setting) => {
                self.conflict.set(Some((setting, conflict)));
                self.stay();
            }
            next => {
                self.sent.set(Some(next.clone()));
                self.backend.act(next);
            }
        }
    }

    /// The welcome doesn't go on after an answer that couldn't be, or wasn't saved.
    fn stay(self) {
        let is_step = |it: &Action| matches!(it, Action::Welcome(_) | Action::EndWelcome);
        self.waiting
            .update(|waiting| waiting.retain(|it| !is_step(it)));
    }

    /// Whether Mavie waits for an answer about something that can't be.
    pub fn has_conflict(self) -> bool {
        self.conflict.with(Option::is_some)
    }

    fn settings_now(self) -> Option<Settings> {
        let screen = self.backend.screen;
        screen.with_untracked(|screen| Some(screen.as_ref()?.settings.clone()))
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
    fn conflict_about(self, about: Setting) -> Memo<Option<(Setting, Conflict)>> {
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

/// A name and its field, which carries that name too: a `select` would add all its choices to it.
/// Below them is what Mavie says if it can't be. `reset` puts back what is saved.
#[component]
fn Field(
    label: &'static str,
    /// Tells which conflicts are about this field. Its value doesn't matter.
    about: Setting,
    changes: Changes,
    reset: impl Fn() + Copy + Send + 'static,
    #[prop(default = None)] trailing: Option<AnyView>,
    children: Children,
) -> impl IntoView {
    let i18n = use_i18n();
    let conflict = changes.conflict_about(about);
    let place = NodeRef::<html::Div>::new();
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
    // The buttons go away under the finger, and the focus with them.
    let answered = move || {
        if let Some(place) = place.get_untracked() {
            _ = place.focus();
        }
    };
    let explanation = move || {
        let (wanted, Conflict { clash, instead }) = conflict.get()?;
        let instead_of_it = match instead {
            Some(instead) => how_about(i18n, instead),
            None => t_string!(i18n, conflict.fine_as_it_is).to_owned(),
        };
        let leave = move |_| {
            answered();
            changes.leave();
        };
        let leave = view! { <QuietAction label=t_string!(i18n, conflict.leave) on_tap=leave /> };
        let answers = match instead {
            Some(instead) => {
                let take = move |_| {
                    answered();
                    changes.want(instead);
                };
                view! {
                    <ActionPair>
                        {leave} <QuietAction label=t_string!(i18n, conflict.take) on_tap=take />
                    </ActionPair>
                }
                .into_any()
            }
            None => leave.into_any(),
        };
        Some(
            view! {
                <p class="pt-1 text-pretty">{reason(i18n, wanted, clash)} " " {instead_of_it}</p>
                <div class="mt-2 grid pb-1.5">{answers}</div>
            }
            .into_any(),
        )
    };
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

fn reason(i18n: I18nContext<Locale>, wanted: Setting, clash: Clash) -> String {
    let time = wanted.time().map(clock_time).unwrap_or_default();
    let words = match clash {
        Clash::OutOfRange => {
            let (least, most) = Settings::bottle_sizes().into_inner();
            return t_string!(i18n, conflict.out_of_range, least, most);
        }
        Clash::StillSilent => return t_string!(i18n, conflict.still_silent, time),
        Clash::SilentAgain => return t_string!(i18n, conflict.silent_again, time),
        Clash::CallsTooEarly if matches!(wanted, Setting::FirstNudge(_)) => {
            t_string!(i18n, conflict.first_nudge)
        }
        Clash::CallsTooEarly => t_string!(i18n, conflict.calls_too_early),
        Clash::AsksFirst => t_string!(i18n, conflict.asks_first),
        Clash::CallsTooLate => t_string!(i18n, conflict.calls_too_late),
        Clash::SlotsTooClose => t_string!(i18n, conflict.slots_too_close),
        Clash::WaterOutOfOrder => t_string!(i18n, conflict.water_out_of_order),
        Clash::MealsTooSoon => t_string!(i18n, conflict.meals_too_soon),
        Clash::HoldsUpMeals => t_string!(i18n, conflict.holds_up_meals),
        Clash::LeavesOutNight => t_string!(i18n, conflict.leaves_out_night),
        Clash::Silences => t_string!(i18n, conflict.silences),
    };
    words.to_owned()
}

fn how_about(i18n: I18nContext<Locale>, instead: Setting) -> String {
    if let Some(time) = instead.time() {
        return t_string!(i18n, conflict.how_about_time, time = clock_time(time));
    }
    match instead {
        Setting::FirstNudge(minutes) => t_string!(i18n, conflict.how_about_minutes, minutes),
        Setting::BottleMl(ml) => t_string!(i18n, conflict.how_about_ml, ml),
        // The others offer only what works.
        _ => String::new(),
    }
}

/// A line that is saved once the owner leaves it: an iPhone's own wheel for a time tells each step
/// on the way as a change. `parse` gives `None` for what makes no sense, and then the saved value
/// comes back.
#[component]
fn Typed<T: PartialEq + Copy + Send + Sync + 'static>(
    label: &'static str,
    kind: &'static str,
    #[prop(optional)] unit: Option<&'static str>,
    changes: Changes,
    saved: Memo<Option<T>>,
    show: fn(T) -> String,
    parse: fn(&str) -> Option<T>,
    setting: impl Fn(T) -> Setting + Copy + Send + 'static,
    /// Any value.
    example: T,
) -> impl IntoView {
    let i18n = use_i18n();
    let field = NodeRef::<html::Input>::new();
    let is_editing = RwSignal::new(false);
    // It isn't left yet, so what another device saves meanwhile must not take its place.
    let is_typed = StoredValue::new(false);
    let shown = move || saved.get().map(show).unwrap_or_default();
    let reset = move || {
        if let Some(field) = field.get_untracked() {
            field.set_value(&untrack(shown));
        }
    };
    Effect::new(move |_| {
        saved.track();
        if !is_typed.get_value() {
            reset();
        }
    });
    let save = move |event| {
        is_editing.set(false);
        is_typed.set_value(false);
        changes.is_typed.set(false);
        // Pages leave their field before they go (`leave_field`). Should one ever not, Chromium
        // still tells the field, but only once the rest is gone.
        let before = saved.try_get_untracked().flatten();
        match parse(&event_target_value(&event)) {
            Some(value) if Some(value) != before => changes.want(setting(value)),
            Some(_) => {}
            None => reset(),
        }
    };
    let on_key = move |event: KeyboardEvent| {
        if event.key() == "Enter"
            && let Some(field) = field.get_untracked()
        {
            _ = field.blur();
        }
    };
    let confirm = move |_| {
        if let Some(field) = field.get_untracked() {
            _ = field.blur();
        }
    };
    let is_numeric = unit.is_some();
    // Placed outside `<label>` so the label stays tied only to `<input>` and tapping OK blurs it.
    let trailing = is_numeric.then(|| {
        view! {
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
        }
        .into_any()
    });
    view! {
        <Field label about=setting(example) changes reset trailing>
            <span class="flex items-center gap-2">
                <input
                    node_ref=field
                    class=if is_numeric { NUMBER_FIELD } else { COMPACT_FIELD }
                    type=kind
                    aria-label=label
                    inputmode=unit.map(|_| "numeric")
                    autocomplete="off"
                    prop:value=untrack(shown)
                    on:focus=move |_| is_editing.set(true)
                    on:input=move |_| {
                        is_editing.set(true);
                        is_typed.set_value(true);
                        changes.is_typed.set(true);
                    }
                    on:blur=save
                    on:keydown=on_key
                />
                {unit}
            </span>
        </Field>
    }
}

#[component]
pub fn TimeField(
    label: &'static str,
    changes: Changes,
    saved: Memo<Option<Time>>,
    setting: impl Fn(Time) -> Setting + Copy + Send + 'static,
) -> impl IntoView {
    let example = Time::midnight();
    let parse = |text: &str| text.parse().ok();
    view! { <Typed label kind="time" changes saved show=clock_time parse setting example /> }
}

#[component]
pub fn NumberField(
    label: &'static str,
    unit: &'static str,
    changes: Changes,
    saved: Memo<Option<u16>>,
    setting: impl Fn(u16) -> Setting + Copy + Send + 'static,
) -> impl IntoView {
    let show = |number: u16| number.to_string();
    let parse = |text: &str| text.trim().parse().ok();
    view! { <Typed label kind="text" unit changes saved show parse setting example=0 /> }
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

/// A settings row with a native-proportioned iOS switch control. Only the switch itself toggles.
#[component]
pub fn SwitchRow(
    label: &'static str,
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
        <div class="list-row flex items-center justify-between gap-x-3">
            <span class="font-medium wrap-anywhere" aria-hidden="true">{label}</span>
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
        </div>
    }
}
