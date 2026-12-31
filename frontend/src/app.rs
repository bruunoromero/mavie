use crate::{
    account::DeleteAccount,
    api::{ApiError, delete_account, fetch_screen, open_screen, send_action},
    clock::{now, watch_clock},
    fuel_drafts::Drafts,
    fuel_editor::FuelEditor,
    fuel_list::{DeletedFuelList, FuelList},
    home::Home,
    i18n::*,
    input::watch_input,
    invitations::{Invitations, InvitationsPage},
    no_screen::{NoScreen, waiting_pose},
    notifications::{Notifications, forget_phone, had_pushes},
    notifications_view::PushTroubleView,
    page_frame::{PageBody, PageFrame},
    pages::{Pages, leave_setting},
    problem::{Problem, ProblemCard},
    routine_page::{EditRoutine, OpenRoutine, RoutineExercisePage, RoutinePage},
    routine_picker::{Picking, RoutinePicker},
    scene::Vignette,
    setting_fields::Changes,
    settings::Settings,
    sign_in,
    sky::follow_sky,
    status_bar::{StatusBar, TopEdge},
    storage::{self, reload_by_itself, take_reloaded_by_itself},
    times::Times,
    unsaved::{Unsaved, forget_screen, keep_screen},
    updates::watch_for_updates,
    workout::WorkoutPage,
    workout_plan::WorkoutPlan,
    workout_sets::Tracking,
};
use jiff::Zoned;
use leptos::{ev, prelude::*, task::spawn_local};
use mavie_rules::{
    Action, BottleResponse, Celebration, Page, PushRepair, PushTrouble, RunningWorkout, Screen,
};
use std::time::Duration;

/// How often an open app checks whether it needs a new screen by itself.
const LOOK_EVERY: Duration = Duration::from_secs(5);

/// Kept on this device while nobody knows whether the account was deleted, also if the app is
/// closed meanwhile.
const DELETING: &str = "deleting_account";

/// Where the app starts anew once an owner is gone, for `SignIn` in no_screen.rs to read: they
/// deleted their account here, or it happened elsewhere.
const DELETED: &str = "/?login=deleted";
const ENDED: &str = "/?login=ended";

#[component]
pub fn App() -> impl IntoView {
    view! {
        <I18nContextProvider>
            <Root />
        </I18nContextProvider>
    }
}

#[component]
fn Root() -> impl IntoView {
    let i18n = use_i18n();
    document().set_title(t_string!(i18n, app_name));
    watch_input();

    let backend = Backend::new();
    let time = watch_clock(backend.screen);
    let sky = follow_sky(time);
    let edge = TopEdge::provide();
    let Backend {
        screen,
        problem,
        busy,
        ..
    } = backend;
    let notifications = Notifications::new();
    let pages = Pages::new();
    provide_context(pages);
    let drafts = Drafts::new(screen);
    let changes = Changes::new(backend);
    let invitations = Invitations::new(backend, pages);
    let open_routine = OpenRoutine::new(backend, changes, pages);
    let picking = Picking::new(backend, i18n, open_routine);
    let tracking = Tracking::new();
    // Signing in again, or closing the app, ends up here with the note still unfinished.
    // A login that didn't work out has something to say first, in the address.
    let is_plain_address = location().search().is_ok_and(|search| search.is_empty());
    if pages.loaded_by_push {
        // It asked for something else. The note stays for the next time.
        drafts.close();
    } else if is_plain_address
        && untrack(|| pages.current()) == Page::Home
        && untrack(|| drafts.open()).is_some_and(|draft| draft.is_changed())
    {
        // Closing it leads to the other notes, as usual.
        pages.open(Page::Fuel);
        pages.open(Page::WriteFuel);
    } else if is_plain_address
        && untrack(|| pages.current()) == Page::Home
        && untrack(|| picking.is_changed())
    {
        pages.open(Page::WorkoutPlan);
    }
    let load = move || {
        backend.ask(None);
        notifications.refresh();
    };

    // A page can also start unseen. Then it counts once it is shown.
    if !take_reloaded_by_itself().unwrap_or(document().hidden()) {
        backend.opening.set_value(Opening::New);
    }
    load();
    backend.save_tracked();
    Effect::new(move |_| {
        backend.screen.with(|screen| {
            if let Some(screen) = screen {
                keep_screen(screen);
            }
        });
    });
    // Says so as soon as the connection is lost, then keeps trying until it is back.
    let offline = window_event_listener(ev::offline, move |_| load());
    let online = window_event_listener(ev::online, move |_| {
        load();
        backend.save_tracked();
    });
    // So does an app that stays open until the day after, while the sky moves on.
    let look_again = move || {
        let is_offline = problem.get_untracked() == Some(Problem::NoScreen(ApiError::Offline));
        if !document().hidden() && (backend.forget_another_day() || is_offline) {
            load();
        }
        if !document().hidden() {
            backend.save_tracked();
        }
    };
    let looks = set_interval_with_handle(look_again, LOOK_EVERY);
    // A Home Screen app is resumed rather than reopened, possibly on another day.
    let come_back = move || {
        backend.forget_another_day();
        backend.opening.set_value(Opening::New);
        load();
        backend.save_tracked();
    };
    let resumed = window_event_listener(ev::visibilitychange, move |_| {
        if document().hidden() {
            backend.was_left.set_value(true);
        } else {
            come_back();
        }
    });
    // The browser can also show this page as it was before the owner left it to sign in.
    let restored = window_event_listener(ev::pageshow, move |shown| {
        if shown.persisted() {
            sign_in::forget();
            backend.problem.set(None);
            come_back();
        }
    });
    // Like the load that it stands in for.
    Effect::new(move |was_tapped: Option<()>| {
        pages.tapped_on_phone.track();
        if was_tapped.is_some() {
            window().scroll_to_with_x_and_y(0., 0.);
            come_back();
        }
    });
    on_cleanup(move || {
        offline.remove();
        online.remove();
        if let Ok(looks) = looks {
            looks.clear();
        }
        resumed.remove();
        restored.remove();
    });

    // A screen may be older than the subscription it calls broken, so ask again before
    // saying so. The effect's own value is whether that request is running.
    let push_repair = move || screen.with(|screen| screen.as_ref().map(Screen::push_repair));
    Effect::new(move |asking: Option<bool>| {
        let asking = asking.unwrap_or(false);
        if !notifications.just_saved.get() || busy.get() {
            return asking;
        }
        if !asking && untrack(push_repair) == Some(PushRepair::SubscribeAnew) {
            backend.ask(None);
            return true;
        }
        notifications.just_saved.set(false);
        false
    });
    // What was said before stays until every answer is in: it must not move an open editor,
    // and without a connection the phone only seems to have trouble.
    let push_trouble = Memo::new(move |said: Option<&Option<PushTrouble>>| {
        let permission = notifications.status.get().permission()?;
        let is_asking = busy.get() || notifications.busy.get() || notifications.just_saved.get();
        screen.with(|screen| match screen {
            Some(screen) if !is_asking => screen.push_trouble(permission, had_pushes()),
            _ => said.copied().flatten(),
        })
    });
    let repair = move || match untrack(push_repair) {
        Some(PushRepair::SubscribeAnew) => notifications.repair(),
        Some(PushRepair::Subscribe) | None => notifications.allow(),
    };

    let is_in_welcome =
        Memo::new(move |_| screen.with(|it| it.as_ref().is_some_and(|it| it.welcome.is_some())));
    // It leads to the home, also if another page was asked for.
    Effect::new(move |_| {
        if is_in_welcome.get() && pages.current() != Page::Home {
            pages.replace(Page::Home);
        }
    });
    // It is on the hill, and so is what whoever isn't signed in sees, whatever page they came for.
    let is_covered = Memo::new(move |_| {
        let is_signed_out = problem.get() == Some(Problem::NoScreen(ApiError::SignedOut));
        !pages.shows_home() && !is_signed_out && !is_in_welcome.get()
    });
    let is_writing = Memo::new(move |_| pages.current() == Page::WriteFuel && is_covered.get());
    // For a new Routine over the plan, and for one that is there over its own page.
    let shows_plan =
        Memo::new(move |_| matches!(pages.current(), Page::WorkoutPlan | Page::Routine));
    let is_picking = Memo::new(move |_| picking.is_open() && shows_plan.get() && is_covered.get());
    // The whole Routine of the Workout that runs, over its page.
    let wants_whole = RwSignal::new(false);
    let is_whole_open = Memo::new(move |_| {
        let is_running =
            screen.with(|it| it.as_ref().is_some_and(|it| it.workout(&now()).is_some()));
        wants_whole.get() && is_running && pages.current() == Page::Workout && is_covered.get()
    });
    let is_below_sheet = Memo::new(move |_| is_picking.get() || is_whole_open.get());
    // What was picked waits for the page to be opened again.
    Effect::new(move |_| {
        let is_idle = || picking.is_open() && !picking.is_changed();
        if !shows_plan.get() && untrack(is_idle) {
            picking.close();
        }
    });
    // What a page had to say was read there, and isn't about what the home offers. The question
    // about meals is a page of its own here.
    Effect::new(move |was: Option<Page>| {
        let page = pages.current();
        if was.is_some_and(|was| was != page) && pages.shows_home() {
            backend.forget_failed_action();
        }
        page
    });
    // Only when it was open before: after a login that failed, the draft must still open
    // once one works.
    Effect::new(move |was_open: Option<bool>| {
        let is_open = pages.current() == Page::WriteFuel;
        if was_open == Some(true) && !is_open {
            drafts.close();
        }
        is_open
    });
    Effect::new(move |_| {
        let is_saved = drafts.settle();
        if is_saved && untrack(|| pages.current()) == Page::WriteFuel {
            pages.replace(Page::Fuel);
        }
    });

    let outdated = watch_for_updates();
    Effect::new(move |_| {
        // Never in the middle of a check-in, of allowing notifications, of typing or of a setting,
        // nor while something is only on the phone.
        let is_changing_set = screen.with(|screen| tracking.is_waiting(screen.as_ref()));
        let is_unsaved = !backend.unsaved.is_empty();
        let is_typing = is_writing.get()
            | changes.is_unfinished()
            | is_picking.get()
            | is_changing_set
            | invitations.is_unfinished()
            | is_unsaved;
        if outdated.get() && !busy.get() && !notifications.busy.get() && !is_typing {
            reload_by_itself(backend.opening.get_value() == Opening::Told);
        }
    });

    // One trouble at a time, except above the editor, where nothing may move.
    let shown_trouble = Memo::new(move |_| {
        let has_no_screen = matches!(problem.get(), Some(Problem::NoScreen(_)));
        push_trouble
            .get()
            .filter(|_| !has_no_screen || is_writing.get())
    });
    let trouble_view = move || {
        shown_trouble.get().map(|trouble| {
            view! { <PushTroubleView trouble busy=notifications.busy repair /> }
        })
    };
    let retry = Callback::new(move |()| load());
    let has_screen = Memo::new(move |_| screen.with(Option::is_some));
    // Every try that ends the same way leaves the page as it is.
    let why_no_screen = Memo::new(move |_| problem.get());
    let no_screen_view = move || {
        let problem = why_no_screen.get();
        let pose = Signal::derive(move || waiting_pose(sky.get(), problem));
        view! {
            {problem.map(|_| view! { <Vignette sky pose /> })}
            <NoScreen problem busy retry />
        }
    };
    let page_content = move |page| match page {
        _ if !has_screen.get() => no_screen_view().into_any(),
        Page::Home | Page::Meals | Page::WriteFuel | Page::Workout => ().into_any(),
        Page::Fuel => view! { <FuelList sky backend drafts pages /> }.into_any(),
        Page::DeletedFuel => view! { <DeletedFuelList backend /> }.into_any(),
        Page::Settings => view! {
            <Settings notifications push_trouble backend changes invitations pages />
        }
        .into_any(),
        Page::Invitations => view! { <InvitationsPage invitations /> }.into_any(),
        Page::DeleteAccount => view! { <DeleteAccount backend invitations pages /> }.into_any(),
        Page::Times => view! { <Times changes /> }.into_any(),
        Page::WorkoutPlan => view! { <WorkoutPlan backend picking open_routine /> }.into_any(),
        Page::Routine => view! { <RoutinePage open_routine picking /> }.into_any(),
        Page::RoutineExercise => view! { <RoutineExercisePage open_routine /> }.into_any(),
    };
    let page_trouble_view = move || {
        let trouble = shown_trouble.get().is_some();
        trouble.then(|| view! { <div class="mb-3 shrink-0">{trouble_view}</div> })
    };
    // It outlives the draft, for as long as the editor is seen to go.
    let is_new_note = Memo::new(move |was_new: Option<&bool>| match drafts.open() {
        Some(draft) => draft.is_new(),
        None => was_new.copied().unwrap_or(true),
    });
    let page_title = move |page| {
        Signal::derive(move || {
            let title = match page {
                // No page lies over the home then.
                Page::Home | Page::Meals => t_string!(i18n, app_name),
                Page::Settings => t_string!(i18n, settings.title),
                Page::Invitations => t_string!(i18n, invitations.title),
                Page::DeleteAccount => t_string!(i18n, account.delete),
                Page::Fuel => t_string!(i18n, fuel.title),
                Page::DeletedFuel => t_string!(i18n, fuel.archive_title),
                Page::WriteFuel if is_new_note.get() => t_string!(i18n, fuel.new_title),
                Page::WriteFuel => t_string!(i18n, fuel.edit_title),
                Page::Times => t_string!(i18n, times.title),
                Page::Workout => t_string!(i18n, workout.title),
                Page::WorkoutPlan => t_string!(i18n, workout_plan.title),
                Page::Routine => return open_routine.name(),
                Page::RoutineExercise => return open_routine.exercise_name(i18n),
            };
            title.to_owned()
        })
    };
    let page_action = move |page| {
        (page == Page::Routine).then(|| {
            view! { <Show when=move || has_screen.get()><EditRoutine open_routine /></Show> }
                .into_any()
        })
    };
    let page_view = move |page, is_covered| {
        // The editor owns its header and stays mounted apart from what the backend says.
        if page == Page::WriteFuel {
            return view! {
                <FuelEditor
                    title=page_title(page)
                    is_covered
                    has_screen
                    retry
                    trouble=page_trouble_view
                    drafts
                    backend
                    pages
                />
            }
            .into_any();
        }
        if page == Page::Workout {
            return view! {
                <WorkoutPage
                    time
                    is_covered
                    has_screen
                    retry
                    trouble=page_trouble_view
                    no_screen=no_screen_view
                    tracking
                    wants_whole
                    is_whole_open
                    backend
                    pages
                />
            }
            .into_any();
        }
        let problem = Signal::derive(move || problem.get().filter(|_| has_screen.get()));
        // A new note is at the top of the list.
        let to_top = (page == Page::Fuel).then_some(drafts.added);
        view! {
            <ProblemCard problem busy retry />
            <PageBody is_covered has_screen to_top>
                {page_trouble_view}
                {move || page_content(page)}
            </PageBody>
        }
        .into_any()
    };

    view! {
        <StatusBar edge sky is_covered />
        <Home time sky backend notifications changes pages is_covered trouble=trouble_view push_trouble retry />
        <Show when=move || is_covered.get()>
            <PageFrame pages is_below_sheet title=page_title action=page_action view=page_view />
        </Show>
        <RoutinePicker picking is_open=is_picking backend retry />
    }
}

/// What the backend last said, and the one request that may be running.
#[derive(Clone, Copy)]
pub struct Backend {
    /// Only ever holds an answer that nothing has cast doubt on since.
    pub screen: RwSignal<Option<Screen>>,
    pub problem: RwSignal<Option<Problem>>,
    pub busy: RwSignal<bool>,
    /// How to celebrate what was just saved. The home takes it out.
    pub celebration: RwSignal<Option<Celebration>>,
    /// What to say to the bottle that was just saved. The home's foot takes it out in time.
    pub bottle_response: RwSignal<Option<BottleResponse>>,
    /// An action that may not have been saved, and when it was taken. The next screen
    /// tells.
    unsure: StoredValue<Option<(Action, Zoned)>>,
    /// Whether the owner left the app since their last action.
    was_left: StoredValue<bool>,
    /// Set it before loading, whenever the owner opened the app or came back to it.
    opening: StoredValue<Opening>,
    /// What was tracked and isn't saved. The `screen` has it all the same.
    unsaved: Unsaved,
    /// Whether that is on its way. It keeps nothing else from running.
    is_saving_tracked: StoredValue<bool>,
    /// How many requests there were that change what is shown.
    asked: StoredValue<u32>,
    /// Whether the one that runs may answer with a screen from before something was saved.
    may_be_old: StoredValue<bool>,
}

/// Whether the backend knows that the owner opened the app. What the app loads by itself must
/// not count as using it.
#[derive(Clone, Copy, PartialEq)]
enum Opening {
    /// No request has told it yet, not even one that is still running.
    New,
    /// The backend may not have taken it, so the next request tells it again.
    Untold,
    Told,
}

impl Backend {
    fn new() -> Self {
        let unsaved = Unsaved::new();
        Self {
            // A Workout goes on at once, also without a signal.
            screen: RwSignal::new(unsaved.last_screen()),
            problem: RwSignal::new(None),
            busy: RwSignal::new(false),
            celebration: RwSignal::new(None),
            bottle_response: RwSignal::new(None),
            unsure: StoredValue::new(None),
            was_left: StoredValue::new(false),
            opening: StoredValue::new(Opening::Told),
            unsaved,
            is_saving_tracked: StoredValue::new(false),
            asked: StoredValue::new(0),
            may_be_old: StoredValue::new(false),
        }
    }

    pub fn act(self, action: Action) {
        self.ask(Some(action));
    }

    /// Takes the owner's action, if there is one, and shows the screen that follows.
    /// One request runs at a time: a tap while busy is dropped.
    pub fn ask(self, action: Option<Action>) {
        if self.busy.get_untracked() {
            return;
        }
        self.busy.set(true);
        self.asked.update_value(|asked| *asked += 1);
        if action.is_some() {
            self.was_left.set_value(false);
        }
        spawn_local(async move {
            let asked = now();
            let answer = match action.clone() {
                Some(action) => self.save(action, &asked).await,
                None => self.load().await,
            };
            let mut answer = match answer {
                // The phone slept until another day before the answer got here.
                Ok(old) if old.is_for(&asked) && !old.is_for(&now()) => self.load().await,
                answer => answer,
            };
            // The owner came back meanwhile, and that load was dropped.
            while self.opening.get_value() == Opening::New {
                answer = self.load().await.or(answer);
            }
            let Some(answer) = self.leave_if_over(answer).await else {
                return;
            };
            self.show(answer, action.map(|action| (action, asked)));
            self.busy.set(false);
            if self.may_be_old.try_update_value(std::mem::take) == Some(true) {
                self.ask(None);
            }
            // What was tracked meanwhile.
            self.save_tracked();
        });
    }

    /// Erases all that the owner stored. The next screen tells if the answer got lost.
    pub fn delete_account(self) {
        if self.busy.get_untracked() {
            return;
        }
        self.busy.set(true);
        self.asked.update_value(|asked| *asked += 1);
        storage::write(DELETING, "yes");
        spawn_local(async move {
            let answer = delete_account().await;
            if answer.is_ok() {
                self.leave_phone(DELETED).await;
                return;
            }
            if answer == Err(ApiError::SignedOut) {
                // It never got that far, so nothing is deleted.
                storage::remove(DELETING);
            }
            self.drop_screen();
            self.problem.set(None);
            self.busy.set(false);
            self.ask(None);
        });
    }

    /// Empties the phone if what it keeps is of somebody who is gone, or isn't the one signed in,
    /// and starts the app anew. Otherwise, `answer` is what to show.
    async fn leave_if_over(
        self,
        answer: Result<Screen, ApiError>,
    ) -> Option<Result<Screen, ApiError>> {
        let is_deleting = storage::read(DELETING).is_some();
        match answer {
            Err(ApiError::AnotherOwner) => {
                self.leave_phone(&location().pathname().unwrap_or_default())
                    .await;
                None
            }
            // It left already, or a session that can't be ended would lead here again and again.
            Err(ApiError::Gone) if has_left() => Some(Err(ApiError::SignedOut)),
            Err(error @ (ApiError::Gone | ApiError::SignedOut))
                if is_deleting || error == ApiError::Gone =>
            {
                // Only the first half of it may have worked. This does the rest, and signs out.
                match delete_account().await {
                    Ok(()) | Err(ApiError::SignedOut) => {
                        let address = if is_deleting { DELETED } else { ENDED };
                        self.leave_phone(address).await;
                        None
                    }
                    Err(error) => {
                        // Not even a Workout goes on.
                        forget_screen();
                        self.drop_screen();
                        Some(Err(error))
                    }
                }
            }
            answer => Some(answer),
        }
    }

    /// Whoever signs in next on this phone, or already has, finds nothing of the owner before.
    async fn leave_phone(self, address: &str) {
        self.drop_screen();
        self.problem.set(None);
        storage::clear();
        forget_phone().await;
        // Again, because what the app holds may have been kept once more as the screen went.
        storage::clear();
        // Whatever the app still holds goes too.
        _ = window().location().replace(address);
    }

    /// Shows and keeps what the owner tracked, and saves it as soon as that works.
    pub fn track(self, workout: RunningWorkout) {
        self.show_workout(&workout);
        self.unsaved.keep(workout);
        self.save_tracked();
    }

    /// The same Workout with something newer in it, or at another exercise.
    pub fn show_workout(self, workout: &RunningWorkout) {
        self.screen.update(|screen| {
            if let Some(screen) = screen {
                screen.go_on_with_workout(workout, false, &now());
            }
        });
    }

    /// Sends what isn't saved. If that fails, nobody needs to hear of it: it is kept, and whoever
    /// calls this next tries again.
    fn save_tracked(self) {
        let Some(workout) = self.unsaved.next() else {
            return;
        };
        if self.is_saving_tracked.get_value() {
            return;
        }
        self.is_saving_tracked.set_value(true);
        let asked = self.asked.get_value();
        spawn_local(async move {
            let answer = send_action(&Action::SaveWorkout(workout.clone())).await;
            self.is_saving_tracked.set_value(false);
            let fresh = match answer {
                Ok(fresh) => fresh,
                // It must not wait on this phone for whoever signs in next.
                Err(ApiError::Gone | ApiError::AnotherOwner) => return self.ask(None),
                Err(_) => return,
            };
            self.unsaved.settle(&workout);
            // Nobody knows which of two answers is newer.
            if self.busy.get_untracked() {
                self.may_be_old.set_value(true);
            } else if self.asked.get_value() != asked || !fresh.is_for(&now()) {
                self.ask(None);
            } else {
                self.show(Ok(fresh), None);
            }
            self.save_tracked();
        });
    }

    /// Sends `action`. Nothing that was tracked may come after the end of its Workout.
    async fn send(self, action: &Action) -> Result<Screen, ApiError> {
        if let Action::FinishWorkout { .. } = action {
            while let Some(workout) = self.unsaved.next() {
                send_action(&Action::SaveWorkout(workout.clone())).await?;
                self.unsaved.settle(&workout);
            }
        }
        send_action(action).await
    }

    async fn load(self) -> Result<Screen, ApiError> {
        if self.opening.get_value() == Opening::Told {
            return fetch_screen().await;
        }
        self.opening.set_value(Opening::Untold);
        let (answer, is_told) = open_screen().await;
        if is_told {
            self.opening_was_told();
        }
        answer
    }

    /// One that came since then is still new.
    fn opening_was_told(self) {
        if self.opening.get_value() == Opening::Untold {
            self.opening.set_value(Opening::Told);
        }
    }

    /// When saving fails, only the answer may have got lost. So the old screen goes, and
    /// a new one is loaded to find out. Only what ends a Workout leaves it: there is often no
    /// signal at a gym, and then the Workout goes on.
    async fn save(self, action: Action, asked: &Zoned) -> Result<Screen, ApiError> {
        match self.send(&action).await {
            Err(ApiError::Offline | ApiError::Failed) => {
                let ends_workout = matches!(
                    action,
                    Action::FinishWorkout { .. } | Action::DiscardWorkout { .. }
                );
                self.unsure.set_value(Some((action, asked.clone())));
                if !ends_workout {
                    self.drop_screen();
                    self.problem.set(None);
                }
                self.load().await
            }
            Ok(screen) => {
                // Whoever does something uses the app too.
                self.opening_was_told();
                if screen.is_too_late(&action) || screen.is_overtaken(&action) {
                    self.unsure.set_value(Some((action, asked.clone())));
                }
                Ok(screen)
            }
            answer => answer,
        }
    }

    /// `taken` is the action that this is the answer to, if any, and when it was taken.
    fn show(self, answer: Result<Screen, ApiError>, taken: Option<(Action, Zoned)>) {
        let is_deleting = storage::read(DELETING).is_some();
        match answer {
            Ok(mut fresh) => {
                storage::remove(DELETING);
                let unsure = self.unsure.try_update_value(Option::take).flatten();
                // Whoever left doesn't come back for a celebration.
                let settled = unsure.as_ref().or(taken.as_ref());
                match settled {
                    Some((action @ Action::AddBottle { .. }, _)) => {
                        self.bottle_response.set(fresh.bottle_response(action));
                    }
                    // One that failed can be tried again.
                    Some((action @ Action::UndoBottle { .. }, at)) if !fresh.lacks(action, at) => {
                        self.bottle_response.set(None);
                    }
                    Some((action @ Action::DiscardWorkout { id, .. }, at))
                        if !fresh.lacks(action, at) =>
                    {
                        self.unsaved.forget(*id);
                    }
                    _ => {}
                }
                let settled = settled.filter(|_| !self.was_left.get_value());
                // One that waits for a page to go stays, unless the owner left.
                if settled.is_some() || self.was_left.get_value() {
                    let celebration =
                        settled.and_then(|(action, at)| fresh.celebration(action, at, &now()));
                    self.celebration.set(celebration);
                }
                self.problem.set(match unsure {
                    Some((action, _)) if fresh.is_too_late(&action) => Some(Problem::TooLate),
                    Some((action, _)) if fresh.is_overtaken(&action) => Some(Problem::Overtaken),
                    Some((action, at)) if fresh.lacks(&action, &at) => Some(Problem::NotSaved),
                    _ if is_deleting => Some(Problem::NotDeleted),
                    _ => None,
                });
                self.screen.update(|screen| {
                    let shown = screen.as_ref().and_then(|it| it.workout(&now()));
                    self.unsaved.complete(&mut fresh, shown);
                    *screen = Some(fresh);
                });
            }
            Err(error) => {
                let trains = |screen: &Screen| screen.workout(&now()).is_some();
                let shown = self.screen.get_untracked().filter(trains);
                let last = shown.or_else(|| self.unsaved.last_screen());
                let last = last.filter(|_| error != ApiError::SignedOut);
                let Some(last) = last else {
                    forget_screen();
                    self.drop_screen();
                    self.problem.set(Some(Problem::NoScreen(error)));
                    return;
                };
                // The Workout goes on as if nothing were wrong.
                self.screen.set(Some(last));
                let unsure = self.unsure.try_update_value(Option::take).flatten();
                self.problem.set(match unsure {
                    Some((Action::FinishWorkout { .. }, _)) if error == ApiError::Offline => {
                        Some(Problem::CannotFinish)
                    }
                    None if is_deleting => Some(Problem::NotDeleted),
                    unsure => unsure.map(|_| Problem::NotSaved),
                });
            }
        }
    }

    /// What the settings show goes with it.
    fn drop_screen(self) {
        leave_setting();
        self.screen.set(None);
    }

    /// Why there is no screen stays, because that is still so.
    pub fn forget_failed_action(self) {
        if self.screen.with_untracked(Option::is_some) {
            self.problem.set(None);
        }
    }

    /// Yesterday's check-in must not pass for today's while a new screen loads. Tells
    /// whether there was one to forget.
    fn forget_another_day(self) -> bool {
        let is_old = |screen: &Option<Screen>| screen.as_ref().is_some_and(|s| !s.is_for(&now()));
        let is_old = self.screen.with_untracked(is_old);
        if is_old {
            self.bottle_response.set(None);
            self.drop_screen();
            self.problem.set(None);
        }
        is_old
    }
}

/// Whether the app started anew because an owner is gone.
fn has_left() -> bool {
    let search = location().search().unwrap_or_default();
    [DELETED, ENDED].iter().any(|it| it[1..] == search)
}
