use crate::{
    api::{ApiError, fetch_screen, send_action},
    clock::now,
    components::{PageBody, PageFrame, StatusBar},
    fuel_drafts::Drafts,
    fuel_editor::FuelEditor,
    fuel_list::FuelList,
    home::Home,
    i18n::*,
    motion::Pose,
    no_screen::NoScreen,
    notifications::{Notifications, had_pushes},
    notifications_view::PushTroubleView,
    pages::Pages,
    problem::{Problem, ProblemCard},
    receipts::{report, watch_for_reports},
    scene::Vignette,
    settings::Settings,
    sky::watch_sky,
    updates::watch_for_updates,
};
use jiff::Zoned;
use leptos::{ev, prelude::*, task::spawn_local};
use mavie_rules::{Action, Celebration, Page, PushRepair, Screen};
use std::time::Duration;

const RETRY_EVERY: Duration = Duration::from_secs(5);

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

    let sky = watch_sky();
    let backend = Backend::new();
    let Backend {
        screen,
        problem,
        busy,
        ..
    } = backend;
    let notifications = Notifications::new();
    let pages = Pages::new();
    let drafts = Drafts::new(screen);
    // Signing in again, or closing the app, ends up here with the note still unfinished.
    // A login that didn't work out has something to say first, in the address.
    let is_plain_address = location().search().is_ok_and(|search| search.is_empty());
    if is_plain_address
        && untrack(|| pages.current()) == Page::Home
        && untrack(|| drafts.open()).is_some_and(|draft| draft.is_changed())
    {
        pages.open(Page::WriteFuel);
    }
    let load = move || {
        backend.ask(None);
        notifications.refresh();
        report();
    };

    load();
    // Says so as soon as the connection is lost, then keeps trying until it is back.
    let offline = window_event_listener(ev::offline, move |_| load());
    let retry = move || {
        let offline = Some(Problem::NoScreen(ApiError::Offline));
        if problem.get_untracked() == offline && !document().hidden() {
            load();
        }
    };
    let retries = set_interval_with_handle(retry, RETRY_EVERY);
    // A Home Screen app is resumed rather than reopened, possibly on another day.
    let resumed = window_event_listener(ev::visibilitychange, move |_| {
        if !document().hidden() {
            backend.forget_another_day();
            load();
        }
    });
    on_cleanup(move || {
        offline.remove();
        if let Ok(retries) = retries {
            retries.clear();
        }
        resumed.remove();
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
    let reported = watch_for_reports();
    Effect::new(move |_| {
        // The current screen may be older than what was just reported.
        if reported.get() && !busy.get() {
            reported.set(false);
            backend.ask(None);
        }
    });
    let push_trouble = Memo::new(move |_| {
        let permission = notifications.status.get().permission()?;
        let trouble = screen.with(|screen| {
            screen
                .as_ref()
                .and_then(|screen| screen.push_trouble(permission, had_pushes()))
        });
        trouble.filter(|_| !notifications.just_saved.get())
    });
    let repair = move || match untrack(push_repair) {
        Some(PushRepair::SubscribeAnew) => notifications.repair(),
        Some(PushRepair::Subscribe) | None => notifications.allow(),
    };

    // The welcome of whoever isn't signed in is on the hill, whatever page they came for.
    let is_covered = Memo::new(move |_| {
        let is_signed_out = problem.get() == Some(Problem::NoScreen(ApiError::SignedOut));
        pages.current() != Page::Home && !is_signed_out
    });
    let is_writing = Memo::new(move |_| pages.current() == Page::WriteFuel && is_covered.get());
    // What a page had to say was read there, and isn't about what the home offers.
    Effect::new(move |was_home: Option<bool>| {
        let is_home = pages.current() == Page::Home;
        if was_home == Some(false) && is_home {
            backend.forget_failed_action();
        }
        is_home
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
        if drafts.settle() && untrack(|| pages.current()) == Page::WriteFuel {
            pages.replace(Page::Fuel);
        }
    });

    let outdated = watch_for_updates();
    Effect::new(move |_| {
        // Never in the middle of a check-in, of allowing notifications or of typing.
        if outdated.get() && !busy.get() && !notifications.busy.get() && !is_writing.get() {
            _ = location().reload();
        }
    });

    let trouble_view = move || {
        push_trouble.get().map(|trouble| {
            view! { <PushTroubleView trouble busy=notifications.busy repair /> }
        })
    };
    let retry = Callback::new(move |()| load());
    let has_screen = Memo::new(move |_| screen.with(Option::is_some));
    let no_screen_view = move || {
        let problem = problem.get();
        view! {
            {problem.map(|_| view! { <Vignette sky pose=Pose::Sitting /> })}
            <NoScreen problem busy retry />
        }
    };
    let page_view = move || match pages.current() {
        _ if !has_screen.get() => no_screen_view().into_any(),
        Page::Home | Page::WriteFuel => ().into_any(),
        Page::Fuel => view! { <FuelList sky backend drafts pages /> }.into_any(),
        Page::Notifications => view! {
            <Settings notifications push_trouble backend />
        }
        .into_any(),
    };
    // Without a screen, only the editor has something else to show.
    let page_problem = Signal::derive(move || {
        let problem = problem.get();
        problem.filter(|_| has_screen.get() || is_writing.get())
    });
    let page_trouble_view = move || {
        let trouble = push_trouble.get().is_some();
        trouble.then(|| view! { <div class="mb-3 shrink-0">{trouble_view}</div> })
    };
    let page_title = move || match pages.current() {
        Page::Home => t_string!(i18n, app_name),
        Page::Notifications => t_string!(i18n, settings.title),
        Page::Fuel => t_string!(i18n, fuel.title),
        Page::WriteFuel if drafts.is_new() => t_string!(i18n, fuel.new_title),
        Page::WriteFuel => t_string!(i18n, fuel.edit_title),
    };
    // What is being typed stays for the next time.
    let close_page = move |_| {
        pages.open(match untrack(|| pages.current()) {
            Page::WriteFuel => Page::Fuel,
            _ => Page::Home,
        });
    };

    view! {
        <StatusBar />
        <Home sky backend notifications pages is_covered trouble=trouble_view retry />
        <Show when=move || is_covered.get()>
            <PageFrame
                title=Signal::derive(page_title)
                close_label=t_string!(i18n, close)
                on_close=close_page
            >
                <ProblemCard problem=page_problem busy retry />
                // The editor is apart from what the backend says, and starts at the top.
                <Show
                    when=move || is_writing.get()
                    fallback=move || {
                        view! {
                            <PageBody>
                                {page_trouble_view}
                                {page_view}
                            </PageBody>
                        }
                    }
                >
                    <PageBody>
                        {page_trouble_view}
                        <FuelEditor drafts backend pages />
                    </PageBody>
                </Show>
            </PageFrame>
        </Show>
    }
}

/// What the backend last said, and the one request that may be running.
#[derive(Clone, Copy)]
pub struct Backend {
    /// Only ever holds an answer that nothing has cast doubt on since.
    pub screen: RwSignal<Option<Screen>>,
    pub problem: RwSignal<Option<Problem>>,
    pub busy: RwSignal<bool>,
    /// Whether the last request was for a test push, and it was sent.
    pub test_sent: RwSignal<bool>,
    /// How to celebrate what was just saved. The home takes it out.
    pub celebration: RwSignal<Option<Celebration>>,
    /// An action that may not have been saved, and when it was taken. The next screen
    /// tells.
    unsure: StoredValue<Option<(Action, Zoned)>>,
}

impl Backend {
    fn new() -> Self {
        Self {
            screen: RwSignal::new(None),
            problem: RwSignal::new(None),
            busy: RwSignal::new(false),
            test_sent: RwSignal::new(false),
            celebration: RwSignal::new(None),
            unsure: StoredValue::new(None),
        }
    }

    pub fn act(self, action: Action) {
        self.ask(Some(action));
    }

    /// Takes the owner's action, if there is one, and shows the screen that follows.
    /// One request runs at a time: a tap while busy is dropped.
    fn ask(self, action: Option<Action>) {
        if self.busy.get_untracked() {
            return;
        }
        self.busy.set(true);
        self.test_sent.set(false);
        spawn_local(async move {
            let asked = now();
            let is_test = action == Some(Action::SendTest);
            let answer = match action.clone() {
                Some(action) => self.save(action, &asked).await,
                None => fetch_screen().await,
            };
            let answer = match answer {
                // The phone slept until another day before the answer got here.
                Ok(old) if old.is_for(&asked) && !old.is_for(&now()) => fetch_screen().await,
                answer => answer,
            };
            self.show(answer, action.map(|action| (action, asked)));
            let is_fine = self.problem.get_untracked().is_none();
            self.test_sent.set(is_fine && is_test);
            self.busy.set(false);
        });
    }

    /// When saving fails, only the answer may have got lost. So the old screen goes, and
    /// a new one is loaded to find out.
    async fn save(self, action: Action, asked: &Zoned) -> Result<Screen, ApiError> {
        match send_action(&action).await {
            Err(ApiError::Offline | ApiError::Failed) => {
                self.unsure.set_value(Some((action, asked.clone())));
                self.screen.set(None);
                self.problem.set(None);
                fetch_screen().await
            }
            Ok(screen) => {
                if screen.is_too_late(&action) {
                    self.unsure.set_value(Some((action, asked.clone())));
                }
                Ok(screen)
            }
            answer => answer,
        }
    }

    /// `taken` is the action that this is the answer to, if any, and when it was taken.
    fn show(self, answer: Result<Screen, ApiError>, taken: Option<(Action, Zoned)>) {
        match answer {
            Ok(fresh) => {
                let unsure = self.unsure.try_update_value(Option::take).flatten();
                let settled = unsure.as_ref().or(taken.as_ref());
                self.celebration
                    .set(settled.and_then(|(action, at)| fresh.celebration(action, at)));
                self.problem.set(match unsure {
                    Some((action, _)) if fresh.is_too_late(&action) => Some(Problem::TooLate),
                    Some((action, _)) if fresh.cannot_tell(&action) => Some(Problem::MaybeNotSent),
                    Some((action, at)) if fresh.lacks(&action, &at) => Some(Problem::NotSaved),
                    _ => None,
                });
                self.screen.set(Some(fresh));
            }
            Err(error) => {
                self.screen.set(None);
                self.problem.set(Some(Problem::NoScreen(error)));
            }
        }
    }

    /// Why there is no screen stays, because that is still so.
    fn forget_failed_action(self) {
        if self.screen.with_untracked(Option::is_some) {
            self.problem.set(None);
        }
    }

    /// Yesterday's check-in must not pass for today's while a new screen loads.
    fn forget_another_day(self) {
        let is_old = |screen: &Option<Screen>| screen.as_ref().is_some_and(|s| !s.is_for(&now()));
        if self.screen.with_untracked(is_old) {
            self.screen.set(None);
            self.problem.set(None);
        }
    }
}
