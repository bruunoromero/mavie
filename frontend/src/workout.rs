//! A Workout, from the sheet that starts one to the page that it runs on.

use crate::{
    app::Backend,
    clock::now,
    components::{Dock, Icon, IconButton, MainAction, Message, QuietAction},
    confirmation::{Confirmation, ConfirmationButton},
    fuel_drafts::random_id,
    fuel_editor::focus,
    i18n::*,
    page_frame::{PAGE_TITLE_ID, PageBody, PageHeader},
    page_gestures::PageGestures,
    pages::Pages,
    problem::ProblemCard,
    sheet::Sheet,
};
use jiff::Zoned;
use leptos::{html, prelude::*};
use mavie_rules::{Action, Habit, Page, RunningWorkout, WorkoutId};

const START_TITLE_ID: &str = "start-sheet-title";

/// "Treino de hoje": what the owner can start. It also leads to the check-in for whoever moved
/// without the app.
///
/// `is_wanted` is what the owner asked for, and `is_open` whether it can be, which also closes it
/// at once when it can't any more: only an uncovered home celebrates.
#[component]
pub fn StartSheet(
    is_open: Memo<bool>,
    is_wanted: RwSignal<bool>,
    backend: Backend,
    pages: Pages,
) -> impl IntoView {
    let i18n = use_i18n();
    let Backend { screen, busy, .. } = backend;
    let dialog = NodeRef::<html::Div>::new();
    let on_close = Callback::new(move |()| is_wanted.set(false));
    // Closed for any reason, it never comes back by itself.
    Effect::new(move |_| {
        if !is_open.get() {
            is_wanted.set(false);
        }
    });
    Effect::new(move |_| {
        pages.tapped.track();
        is_wanted.set(false);
    });

    // Once a screen shows the one that was started here, its page opens.
    let started = StoredValue::new(None::<WorkoutId>);
    Effect::new(move |_| {
        let running = screen.with(|screen| Some(screen.as_ref()?.workout(&now()).map(|it| it.id)));
        // A lost answer is still looked up.
        let Some(running) = running else {
            return;
        };
        let started = started.try_update_value(Option::take).flatten();
        if started.is_some() && started == running && untrack(|| pages.shows_home()) {
            pages.open(Page::Workout);
        }
    });
    let start = move |_| {
        let id = WorkoutId(random_id());
        started.set_value(Some(id));
        backend.act(Action::StartWorkout(id));
    };
    let moved_already = move |_| backend.act(Action::CheckIn(Habit::Movement));
    view! {
        <Sheet is_open title_id=START_TITLE_ID dialog is_busy=busy on_close>
            <Message
                title=view! { <span id=START_TITLE_ID>{t_string!(i18n, workout.title)}</span> }
                lead=t_string!(i18n, workout.lead).into_any()
            >
                <MainAction label=t_string!(i18n, workout.start) disabled=busy on_tap=start />
                <QuietAction
                    label=t_string!(i18n, check_in.moved_already)
                    disabled=busy
                    on_tap=moved_already
                />
            </Message>
        </Sheet>
    }
}

/// What the owner sees while a Workout runs. Leaving the page leaves it running, and once none
/// runs, the page leaves by itself.
#[component]
pub fn WorkoutPage(
    time: ReadSignal<Zoned>,
    is_covered: Memo<bool>,
    has_screen: Memo<bool>,
    retry: Callback<()>,
    #[prop(into)] trouble: ViewFn,
    /// In place of what the page says, as long as there is no screen.
    #[prop(into)]
    no_screen: ViewFn,
    backend: Backend,
    pages: Pages,
) -> impl IntoView {
    let i18n = use_i18n();
    let gestures = expect_context::<PageGestures>();
    let Backend {
        screen,
        problem,
        busy,
        ..
    } = backend;
    let running = Memo::new(move |_| {
        time.track();
        screen.with(|screen| screen.as_ref()?.workout(&now()))
    });
    Effect::new(move |was_running: Option<bool>| {
        let was_running = was_running.unwrap_or(false);
        let is_running = running.with(Option::is_some);
        if is_running || !has_screen.get() {
            return is_running || was_running;
        }
        if was_running {
            gestures.close_all();
        } else {
            // The address was that of one from before.
            pages.close_all();
        }
        false
    });
    let act = move |action: fn(RunningWorkout) -> Action| {
        if let Some(running) = running.get_untracked() {
            backend.act(action(running));
        }
    };
    let finish = move |_| {
        act(|RunningWorkout { id, day, .. }| Action::FinishWorkout { id, day });
    };

    let confirm_discard = RwSignal::new(false);
    let discard_button = NodeRef::<html::Button>::new();
    Effect::new(move |_| {
        if is_covered.get() || running.with(Option::is_none) {
            confirm_discard.set(false);
        }
    });
    let discard = move |_| {
        confirm_discard.set(false);
        act(|running| Action::DiscardWorkout(running.id));
    };
    let keep_going = Callback::new(move |()| {
        confirm_discard.set(false);
        if let Some(button) = discard_button.get_untracked() {
            focus(&button);
        }
    });

    let shown_problem = Signal::derive(move || problem.get().filter(|_| has_screen.get()));
    let content = move || {
        if !has_screen.get() {
            return no_screen.run();
        }
        view! {
            <div class="my-auto shrink-0 py-6 text-center">
                <h1 id=PAGE_TITLE_ID class="text-title text-balance wrap-anywhere hyphens-auto">
                    {t_string!(i18n, workout.at_your_pace)}
                </h1>
                <p class="mt-1.25 text-lead text-pretty opacity-85">
                    {t_string!(i18n, workout.running_lead)}
                </p>
            </div>
            <Dock>
                <MainAction label=t_string!(i18n, workout.finish) disabled=busy on_tap=finish />
            </Dock>
        }
        .into_any()
    };
    view! {
        <PageHeader class="flex items-center justify-between gap-2 px-5">
            <IconButton
                class="glass"
                icon=Icon::Down
                label=t_string!(i18n, workout.to_home)
                on_tap=move |_| gestures.close_all()
            />
            <Show when=move || has_screen.get()>
                <IconButton
                    attr:disabled=busy
                    attr:aria-haspopup="dialog"
                    node_ref=discard_button
                    class="glass"
                    icon=Icon::Discard
                    label=t_string!(i18n, workout.discard)
                    on_tap=move |_| confirm_discard.set(true)
                />
            </Show>
        </PageHeader>
        <ProblemCard problem=shown_problem busy retry />
        <PageBody is_covered has_screen to_top=None>
            {move || trouble.run()}
            {content}
        </PageBody>
        <Confirmation
            open=confirm_discard
            source=discard_button
            title=t_string!(i18n, workout.discard_question)
            go_on_label=t_string!(i18n, workout.keep_going)
            on_go_on=keep_going
        >
            <ConfirmationButton
                label=t_string!(i18n, workout.discard_action)
                is_destructive=true
                on_tap=discard
            />
        </Confirmation>
    }
}
