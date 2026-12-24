use crate::i18n::*;
use jiff::civil::{Date, DateTime};
use leptos::prelude::*;
use mavie_rules::{Arrival, LoggedPush, TestLog};

/// How the pushes of each test week arrived, newest week first.
#[component]
pub fn PushLog(#[prop(into)] logs: Signal<Vec<TestLog>>) -> impl IntoView {
    let i18n = use_i18n();

    view! {
        <Show when=move || logs.with(|logs| !logs.is_empty())>
            <section class="log">
                <h2>{t!(i18n, push_log.title)}</h2>
                <p>{t!(i18n, push_log.measured)}</p>
                {move || {
                    logs.get()
                        .into_iter()
                        .enumerate()
                        .map(|(index, log)| view! { <Week log is_newest=index == 0 /> })
                        .collect_view()
                }}
            </section>
        </Show>
    }
}

#[component]
fn Week(log: TestLog, is_newest: bool) -> impl IntoView {
    let i18n = use_i18n();
    let day = |push: Option<&LoggedPush>| push.map(|push| day(push.planned.date()));
    let (first, last) = (day(log.pushes.last()), day(log.pushes.first()));
    let in_time = log.count(Arrival::InTime);
    let judged = log.judged();
    let late = log.count(Arrival::Late);
    let not_received = log.count(Arrival::NotReceived);
    let not_sent = log.count(Arrival::NotSent);
    let days: Vec<_> = log
        .pushes
        .chunk_by(|one, next| one.planned.date() == next.planned.date())
        .map(|pushes| view! { <Day pushes=pushes.to_vec() /> })
        .collect();

    view! {
        <details open=is_newest>
            <summary>{t!(i18n, push_log.week, first, last)}</summary>
            {match log.percent_in_time() {
                Some(percent) => {
                    view! {
                        <p class="share">{t!(i18n, push_log.share, percent)}</p>
                        <p>{t!(i18n, push_log.in_time, in_time, judged)}</p>
                        <p>{t!(i18n, push_log.others, late, not_received, not_sent)}</p>
                    }
                        .into_any()
                }
                None => view! { <p>{t!(i18n, push_log.too_early)}</p> }.into_any(),
            }}
            <table>
                <thead>
                    <tr>
                        <th scope="col">{t!(i18n, push_log.planned)}</th>
                        <th scope="col">{t!(i18n, push_log.sent)}</th>
                        <th scope="col">{t!(i18n, push_log.received)}</th>
                    </tr>
                </thead>
                {days}
            </table>
        </details>
    }
}

/// The pushes of one day, which are never none.
#[component]
fn Day(pushes: Vec<LoggedPush>) -> impl IntoView {
    let date = pushes.first().map(|push| day(push.planned.date()));

    view! {
        <tbody>
            <tr>
                <th colspan="3" scope="rowgroup">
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
        <tr class:missed=is_late || is_missing>
            <td>{push.planned.strftime("%H:%M").to_string()}</td>
            <td>{sent}</td>
            <td>
                {received} <Show when=move || is_late>
                    <br />
                    {t!(i18n, push_log.late)}
                </Show>
            </td>
        </tr>
    }
}

fn day(date: Date) -> String {
    format!("{}/{}", date.day(), date.month())
}

fn second(at: DateTime) -> String {
    at.strftime("%H:%M:%S").to_string()
}
