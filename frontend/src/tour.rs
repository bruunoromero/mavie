//! What Mavie points out on the home, once, right after the welcome. The rules say when
//! (`rules/src/tour.rs`).

use crate::{
    components::QuietAction,
    i18n::*,
    input::is_same_tap,
    sheet::{focus_first, keep_focus},
    status_bar::TopEdge,
};
use leptos::{html, portal::Portal, prelude::*};
use leptos_i18n::I18nContext;

/// What it points at, in order, by the `data-tour` that it has on the home.
#[derive(Clone, Copy, PartialEq)]
enum Stop {
    Notes,
    WorkoutPlan,
    Settings,
    Flowers,
}

impl Stop {
    const ALL: [Self; 4] = [
        Self::Notes,
        Self::WorkoutPlan,
        Self::Settings,
        Self::Flowers,
    ];

    fn selector(self) -> &'static str {
        match self {
            Self::Notes => "[data-tour=notes]",
            Self::WorkoutPlan => "[data-tour=workout_plan]",
            Self::Settings => "[data-tour=settings]",
            Self::Flowers => "[data-tour=flowers]",
        }
    }

    fn words(self, i18n: I18nContext<Locale>) -> (&'static str, &'static str) {
        match self {
            Self::Notes => (
                t_string!(i18n, tour.notes),
                t_string!(i18n, tour.notes_lead),
            ),
            Self::WorkoutPlan => (
                t_string!(i18n, tour.workout_plan),
                t_string!(i18n, tour.workout_plan_lead),
            ),
            Self::Settings => (
                t_string!(i18n, tour.settings),
                t_string!(i18n, tour.settings_lead),
            ),
            Self::Flowers => (
                t_string!(i18n, tour.flowers),
                t_string!(i18n, tour.flowers_lead),
            ),
        }
    }
}

/// The light around what it points at, in pixels of the window.
#[derive(Clone, Copy, Default, PartialEq)]
struct Light {
    left: f64,
    top: f64,
    width: f64,
    height: f64,
}

impl Light {
    const AROUND: f64 = 5.;

    fn on(stop: Stop) -> Option<Self> {
        let target = document().query_selector(stop.selector()).ok()??;
        let target = target.get_bounding_client_rect();
        Some(Self {
            left: target.left() - Self::AROUND,
            top: target.top() - Self::AROUND,
            width: target.width() + 2. * Self::AROUND,
            height: target.height() + 2. * Self::AROUND,
        })
    }
}

/// Lies over the home, which whoever shows it takes out of reach. A tap beside it does nothing, or
/// it would be over for good by accident.
#[component]
pub fn Tour(is_open: Memo<bool>, on_end: Callback<()>) -> impl IntoView {
    view! {
        <Portal>{move || is_open.get().then(|| view! { <Opened on_end /> })}</Portal>
    }
}

#[component]
fn Opened(on_end: Callback<()>) -> impl IntoView {
    let i18n = use_i18n();
    let edge = expect_context::<TopEdge>();
    edge.is_dimmed.set(true);
    on_cleanup(move || _ = edge.is_dimmed.try_set(false));
    // What it points at is at the top of the home, which large text makes scroll.
    window().scroll_to_with_x_and_y(0., 0.);

    let at = RwSignal::new(0_usize);
    let stop = move || Stop::ALL[at.get()];
    let is_last = move || at.get() + 1 == Stop::ALL.len();
    let light = RwSignal::new(Light::default());
    follow(at, light);

    let dialog = NodeRef::<html::Div>::new();
    keep_focus(dialog, on_end);
    Effect::new(move |_| {
        at.track();
        if let Some(dialog) = dialog.get() {
            focus_first(dialog);
        }
    });
    let last_tap = StoredValue::new(0.);
    let go_on = move |_| {
        // The second of two quick taps would pass a stop that nobody saw.
        if is_same_tap(last_tap) {
            return;
        }
        if at.get_untracked() + 1 == Stop::ALL.len() {
            on_end.run(());
        } else {
            at.update(|at| *at += 1);
        }
    };
    view! {
        <div class="fixed inset-0 z-20 touch-none animate-appear overflow-hidden">
            <div
                data-light
                class="absolute rounded-sheet shadow-around transition-[left,top,width,height] duration-slide"
                style:left=move || format!("{}px", light.get().left)
                style:top=move || format!("{}px", light.get().top)
                style:width=move || format!("{}px", light.get().width)
                style:height=move || format!("{}px", light.get().height)
                aria-hidden="true"
            ></div>
            <div
                class="absolute inset-x-0 mx-auto mt-3 max-w-half-sheet px-3"
                style:top=move || format!("{}px", light.get().top + light.get().height)
            >
                <div
                    node_ref=dialog
                    role="dialog"
                    aria-modal="true"
                    aria-labelledby="tour-title"
                    class="rounded-group bg-sheet px-5 pt-4 pb-2 shadow-lifted"
                >
                    <div role="status">
                        <h2 id="tour-title" class="text-button text-balance">
                            {move || stop().words(i18n).0}
                        </h2>
                        <p class="mt-1 text-pretty">{move || stop().words(i18n).1}</p>
                    </div>
                    <div class="-mx-2.5 mt-1 flex flex-wrap items-center justify-between">
                        {move || {
                            (!is_last())
                                .then(|| {
                                    view! {
                                        <QuietAction
                                            label=t_string!(i18n, tour.skip)
                                            on_tap=move |_| on_end.run(())
                                        />
                                    }
                                })
                        }}
                        <div class="ml-auto text-tint">
                            {move || {
                                let label = if is_last() {
                                    t_string!(i18n, tour.end)
                                } else {
                                    t_string!(i18n, tour.next)
                                };
                                view! { <QuietAction label on_tap=go_on /> }
                            }}
                        </div>
                    </div>
                </div>
            </div>
        </div>
    }
}

/// Keeps the light on what it points at, which moves with the panel and the size of the window.
fn follow(at: RwSignal<usize>, light: RwSignal<Light>) {
    fn look(at: RwSignal<usize>, light: RwSignal<Light>) {
        // It is gone once the Tour is.
        let Some(stop) = at.try_get_untracked().map(|at| Stop::ALL[at]) else {
            return;
        };
        if let Some(now) = Light::on(stop)
            && light
                .try_get_untracked()
                .is_some_and(|before| before != now)
        {
            light.set(now);
        }
        request_animation_frame(move || look(at, light));
    }
    look(at, light);
}
