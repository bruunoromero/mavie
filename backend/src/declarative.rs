//! The body of a push that iPhones show by themselves, as "Declarative Web Push".
//!
//! `NotificationPayload` in WebKit and the Push API say what it may contain. What must never
//! be added is in docs/pushes.md, and `e2e/push-service.mjs` checks every push for it.

use mavie_rules::Push;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use worker::Url;

/// The one source of the words, also for the service worker.
const LOCALE: &str = include_str!("../../frontend/locales/pt-BR.json");
/// Makes a push declarative.
const MAGIC: u32 = 8030;

#[derive(Deserialize)]
struct Locale {
    /// By message, as it is named in JSON.
    push: BTreeMap<String, Words>,
}

#[derive(Deserialize)]
struct Words {
    title: String,
    body: String,
}

#[derive(Serialize)]
struct Declarative<'a> {
    web_push: u32,
    notification: Notification,
    /// What the service worker reads, where the browser leaves the push to it. An older one
    /// knows nothing else.
    #[serde(flatten)]
    push: &'a Push,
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
    let Words { title, body } = words(push)?;
    let navigate = Url::parse(app).ok()?.join(&push.address()).ok()?;
    let declarative = Declarative {
        web_push: MAGIC,
        notification: Notification {
            title,
            body,
            navigate: navigate.into(),
        },
        push,
    };
    serde_json::to_vec(&declarative).ok()
}

/// The same as `wordsOf` in frontend/service-worker.js chooses.
fn words(push: &Push) -> Option<Words> {
    let mut all = serde_json::from_str::<Locale>(LOCALE).ok()?.push;
    if let Some(note) = &push.note {
        let Words { title, body } = all.remove("with_note")?;
        let title = title.replace("{{ note }}", note);
        return Some(Words { title, body });
    }
    let message = serde_json::to_value(push.message).ok()?;
    let own = all.remove(message.as_str()?);
    own.or_else(|| all.remove("unknown"))
}
