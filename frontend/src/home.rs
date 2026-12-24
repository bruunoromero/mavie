//! The home: Mavie on the hill, and a sheet with the one thing to do.

use crate::{
    app::Backend,
    celebrations::Celebrations,
    components::{Icon, IconButton, MainAction, Message, QuietAction, Quote, Sheet},
    i18n::*,
    motion::Pose,
    pages::Pages,
    scene::Scene,
};
use leptos::prelude::*;
use mavie_rules::{Action, Mood, Page, Screen, Sky, mood};

/// It stays below an open page, out of reach.
///
/// `trouble` and `problem` are what every page says when something is wrong. `no_screen`
/// takes the place of the message while there is no screen from the backend.
#[component]
pub fn Home(
    #[prop(into)] sky: Signal<Sky>,
    backend: Backend,
    pages: Pages,
    #[prop(into)] trouble: ViewFn,
    #[prop(into)] no_screen: ViewFn,
    #[prop(into)] problem: ViewFn,
) -> impl IntoView {
    let i18n = use_i18n();
    let Backend { screen, busy, .. } = backend;
    let is_covered = Memo::new(move |_| pages.current() != Page::Home);
    let celebrations = Celebrations::new(backend.celebration, is_covered);
    let has_icons = Memo::new(move |_| screen.with(Option::is_some) && !is_covered.get());
    // Only what the message depends on, so that it stays put when the same comes again.
    let movement = Memo::new(move |_| {
        screen.with(|screen| {
            screen
                .as_ref()
                .map(|screen| (screen.habit, screen.checked_in))
        })
    });
    let flowers = Memo::new(move |_| {
        screen.with(|screen| screen.as_ref().map(Screen::flowers).unwrap_or_default())
    });
    let note =
        Memo::new(move |_| screen.with(|screen| screen.as_ref()?.note_of_day().map(str::to_owned)));

    let pose = Memo::new(move |_| {
        let checked_in = movement.get().is_some_and(|(_, checked_in)| checked_in);
        match mood(sky.get(), checked_in) {
            Mood::Asleep => Pose::Sleeping,
            Mood::Happy => Pose::ArmsUp,
            Mood::Ready => Pose::Standing,
        }
    });

    view! {
        <main
            class="isolate mx-auto flex min-h-dvh max-w-app flex-col overflow-clip select-none"
            inert=is_covered
            on:pointerdown:capture=move |_| celebrations.touched()
            on:click:capture=move |tap| celebrations.tapped(&tap)
        >
            <Scene sky pose flowers celebration=celebrations.playing>
                <Show when=move || has_icons.get()>
                    <nav class="absolute top-[calc(env(safe-area-inset-top)+--spacing(2.5))] right-2.5 flex gap-1 text-on-sky">
                        <IconButton
                            icon=Icon::Notes
                            label=t_string!(i18n, fuel.title)
                            on_tap=move |_| pages.open(Page::Fuel)
                        />
                        // The notifications are the only settings so far.
                        <IconButton
                            icon=Icon::Settings
                            label=t_string!(i18n, settings.title)
                            on_tap=move |_| pages.open(Page::Notifications)
                        />
                    </nav>
                </Show>
            </Scene>
            <Sheet>
                <div class="old">{move || trouble.run()}</div>
                {move || match movement.get() {
                    None => view! { <div class="old">{no_screen.run()}</div> }.into_any(),
                    Some((habit, false)) => {
                        view! {
                            <Message
                                title=t_string!(i18n, check_in.invite)
                                lead=t_string!(i18n, check_in.invite_lead)
                            >
                                <MainAction
                                    label=t_string!(i18n, check_in.make)
                                    disabled=busy
                                    on_tap=move |_| backend.act(Action::CheckIn(habit))
                                />
                            </Message>
                        }
                            .into_any()
                    }
                    Some((habit, true)) => {
                        view! {
                            <Message
                                title=t_string!(i18n, check_in.done)
                                lead=t_string!(i18n, check_in.done_lead)
                            >
                                <QuietAction
                                    label=t_string!(i18n, check_in.undo)
                                    disabled=busy
                                    on_tap=move |_| backend.act(Action::UndoCheckIn(habit))
                                />
                            </Message>
                        }
                            .into_any()
                    }
                }}
                {move || note.get().map(|text| view! { <Quote text /> })}
                <div class="old">{problem.run()}</div>
            </Sheet>
        </main>
    }
}
