use crate::i18n::*;
use jiff::civil::Date;
use leptos::prelude::*;
use mavie_rules::Action;

/// Starts and stops the week of test pushes. Stopping must work even when notifications
/// don't.
#[component]
pub fn TestWeek(
    /// The day the running test ends, if one runs.
    ends: Signal<Option<Date>>,
    #[prop(into)] can_start: Signal<bool>,
    #[prop(into)] busy: Signal<bool>,
    act: impl Fn(Action) + Copy + Send + 'static,
) -> impl IntoView {
    let i18n = use_i18n();

    move || match ends.get() {
        Some(ends) => view! {
            <p>
                {t!(i18n, test_week.running, day = ends.day(), month = ends.month())}
            </p>
            <button class="quiet" disabled=busy on:click=move |_| act(Action::StopTestWeek)>
                {t!(i18n, test_week.stop)}
            </button>
        }
        .into_any(),
        None if can_start.get() => view! {
            <p>{t!(i18n, test_week.intro)}</p>
            <button disabled=busy on:click=move |_| act(Action::StartTestWeek)>
                {t!(i18n, test_week.start)}
            </button>
        }
        .into_any(),
        None => ().into_any(),
    }
}
