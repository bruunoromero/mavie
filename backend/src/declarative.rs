//! The body of a push that iPhones show by themselves, as "Declarative Web Push".
//!
//! `NotificationPayload` in WebKit and the Push API say what it may contain. What must never
//! be added is in docs/pushes.md, and `e2e/push-service.mjs` checks every push for it.

use mavie_rules::{Message, Page, Push};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use worker::Url;

/// The one source of the words, also for the service worker.
const LOCALE: &str = include_str!("../../frontend/locales/pt-BR.json");
/// Makes a push declarative.
const MAGIC: u32 = 8030;

#[derive(Deserialize)]
struct Locale {
    /// By message, as it is named in JSON, and then by wording.
    push: BTreeMap<String, BTreeMap<String, Words>>,
}

#[derive(Deserialize)]
struct Words {
    title: String,
    body: String,
    /// In place of the shared one above a note, which stands in for the body.
    title_with_note: Option<String>,
}

#[derive(Serialize)]
struct Declarative {
    web_push: u32,
    notification: Notification,
    /// What the service worker reads next to the words, where the browser leaves the push to it.
    message: Message,
    opens: Page,
}

#[derive(Serialize)]
struct Notification {
    title: String,
    body: String,
    /// The whole address that a tap opens.
    navigate: String,
}

/// `None` if there are no words for it, or if `app` is no address. It can then still be sent as
/// an ordinary one.
pub fn declarative(push: &Push, app: &str) -> Option<Vec<u8>> {
    let (title, body) = words(push)?;
    let navigate = Url::parse(app).ok()?.join(&push.address()).ok()?;
    let declarative = Declarative {
        web_push: MAGIC,
        notification: Notification {
            title,
            body,
            navigate: navigate.into(),
        },
        message: push.message,
        opens: push.opens,
    };
    serde_json::to_vec(&declarative).ok()
}

fn words(push: &Push) -> Option<(String, String)> {
    let mut all = serde_json::from_str::<Locale>(LOCALE).ok()?.push;
    let message = serde_json::to_value(push.message).ok()?;
    let wording = format!("wording_{}", push.wording);
    let mut take = |name: &str| all.remove(name)?.remove(&wording);
    let own = take(message.as_str()?);
    if let Some(note) = &push.note {
        let with_note = take("with_note")?;
        let title = own.and_then(|own| own.title_with_note);
        let body = with_note.body.replace("{{ note }}", note);
        return Some((title.unwrap_or(with_note.title), body));
    }
    let own = own?;
    Some((own.title, own.body))
}
