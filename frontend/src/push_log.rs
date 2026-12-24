use crate::{
    components::{SettingsGroup, SettingsSection},
    i18n::*,
};
use jiff::civil::DateTime;
use leptos::prelude::*;
use mavie_rules::{Arrival, LoggedPush, TestLog};

/// How the pushes of each test week arrived, newest week first.
#[component]
pub fn PushLog(#[prop(into)] logs: Signal<Vec<TestLog>>) -> impl IntoView {
    let i18n = use_i18n();

    view! {
        <Show when=move || logs.with(|logs| !logs.is_empty())>
            <SettingsSection title=t_string!(i18n, push_log.title)>
                <For each=move || logs.get() key=first_planned let:log>
                    <Week first=first_planned(&log) logs />
                </For>
                <p class="px-4 text-small text-pretty">{t!(i18n, push_log.measured)}</p>
            </SettingsSection>
        </Show>
    }
}

/// Tells one week from another, also when more of its pushes come.
fn first_planned(log: &TestLog) -> Option<DateTime> {
    log.pushes.last().map(|push| push.planned)
}

/// It stays in place while its numbers change, so that an open list stays open.
#[component]
fn Week(first: Option<DateTime>, logs: Signal<Vec<TestLog>>) -> impl IntoView {
    let i18n = use_i18n();
    let log = Memo::new(move |_| {
        logs.with(|logs| logs.iter().find(|log| first_planned(log) == first).cloned())
    });
    let days = move || {
        let pushes = log.get().map(|log| log.pushes).unwrap_or_default();
        pushes
            .chunk_by(|one, next| one.planned.date() == next.planned.date())
            .map(|pushes| view! { <Day pushes=pushes.to_vec() /> })
            .collect_view()
    };

    view! {
        <SettingsGroup>
            <div class="py-3">{move || log.get().map(|log| view! { <Summary log /> })}</div>
            <details class="group">
                <summary class="flex min-h-14 cursor-pointer list-none items-center justify-between gap-3 py-2 font-medium transition duration-press active:opacity-60 [&::-webkit-details-marker]:hidden">
                    {t!(i18n, push_log.each)}
                    <svg
                        class="size-5 shrink-0 fill-none stroke-current transition group-open:rotate-180"
                        viewBox="0 0 24 24"
                        stroke-width="2"
                        stroke-linecap="round"
                        stroke-linejoin="round"
                        aria-hidden="true"
                    >
                        <path d="M6 9l6 6l6-6" />
                    </svg>
                </summary>
                // With very large text it scrolls sideways, rather than running over the edge.
                <div class="mb-3 overflow-x-auto">
                    <table class="w-full text-left tabular-nums">
                        <thead class="text-small opacity-80">
                            <tr>
                                <Heading>{t!(i18n, push_log.planned)}</Heading>
                                <Heading>{t!(i18n, push_log.sent)}</Heading>
                                <Heading>{t!(i18n, push_log.received)}</Heading>
                            </tr>
                        </thead>
                        {days}
                    </table>
                </div>
            </details>
        </SettingsGroup>
    }
}

#[component]
fn Heading(children: Children) -> impl IntoView {
    view! {
        <th scope="col" class="w-1/3 pr-2 font-normal">
            {children()}
        </th>
    }
}

#[component]
fn Summary(log: TestLog) -> impl IntoView {
    let i18n = use_i18n();
    let dates = log
        .pushes
        .last()
        .zip(log.pushes.first())
        .map(|(first, last)| {
            t!(
                i18n,
                push_log.week,
                first_day = first.planned.day(),
                first_month = first.planned.month(),
                last_day = last.planned.day(),
                last_month = last.planned.month()
            )
        });
    let in_time = log.count(Arrival::InTime);
    let judged = log.judged();
    let late = log.count(Arrival::Late);
    let not_received = log.count(Arrival::NotReceived);
    let not_sent = log.count(Arrival::NotSent);

    view! {
        <h3>{dates}</h3>
        {match log.percent_in_time() {
            Some(percent) => {
                view! {
                    <p class="mt-1.5 text-title">{t!(i18n, push_log.share, percent)}</p>
                    <p class="text-lead text-pretty">
                        {t!(i18n, push_log.in_time, in_time, judged)}
                    </p>
                    <p class="mt-1.5 text-small text-pretty">
                        {t!(i18n, push_log.others, late, not_received, not_sent)}
                    </p>
                }
                    .into_any()
            }
            None => view! { <p class="mt-1.5 text-pretty">{t!(i18n, push_log.too_early)}</p> }.into_any(),
        }}
    }
}

/// The pushes of one day, which are never none.
#[component]
fn Day(pushes: Vec<LoggedPush>) -> impl IntoView {
    let i18n = use_i18n();
    let date = pushes.first().map(|push| {
        let (day, month) = (push.planned.day(), push.planned.month());
        t!(i18n, push_log.day, day, month)
    });

    view! {
        <tbody>
            <tr>
                <th colspan="3" scope="rowgroup" class="border-b border-line pt-4 pb-1 font-semibold">
                    {date}
                </th>
            </tr>
            {pushes.into_iter().map(|push| view! { <Row push /> }).collect_view()}
        </tbody>
    }
}

#[component]
fn Row(push: LoggedPush) -> impl IntoView {
    let i18n = use_i18n();
    let sent = match push.sent {
        Some(at) => second(at),
        None if push.arrival == Arrival::NotSent => t_string!(i18n, push_log.not_sent).to_owned(),
        None => "–".to_owned(),
    };
    let received = match push.received {
        Some(at) => second(at),
        None if push.arrival == Arrival::NotReceived => {
            t_string!(i18n, push_log.not_received).to_owned()
        }
        None if push.arrival == Arrival::Waiting => t_string!(i18n, push_log.waiting).to_owned(),
        None => "–".to_owned(),
    };
    let is_late = push.arrival == Arrival::Late;
    let is_missing = matches!(push.arrival, Arrival::NotReceived | Arrival::NotSent);

    view! {
        <tr class="align-top" class=("font-semibold", is_late || is_missing)>
            <td class="py-1.5 pr-2">{push.planned.strftime("%H:%M").to_string()}</td>
            <td class="py-1.5 pr-2">{sent}</td>
            <td class="py-1.5 pr-2">
                {received} <Show when=move || is_late>
                    <br />
                    {t!(i18n, push_log.late)}
                </Show>
            </td>
        </tr>
    }
}

fn second(at: DateTime) -> String {
    at.strftime("%H:%M:%S").to_string()
}
