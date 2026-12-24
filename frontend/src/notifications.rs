//! Whether this phone gets pushes, and the way to turn them on.

use crate::api::{ApiError, fetch_push_key, save_subscription};
use js_sys::{Promise, Reflect};
use leptos::{
    prelude::*,
    task::spawn_local,
    wasm_bindgen::{JsCast, JsValue},
};
use wasm_bindgen_futures::JsFuture;
use web_sys::{
    DomException, Notification, NotificationPermission, PushManager, PushSubscription,
    PushSubscriptionOptionsInit, ServiceWorkerRegistration,
};

/// The browser gives no limit of its own for these steps.
const TIMEOUT_MS: i32 = 15_000;

/// Where this phone stands. Only the phone knows, so no `Screen` has it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Status {
    Checking,
    /// iPhones offer pushes only to apps on the Home Screen.
    NotInstalled,
    /// Installed, on a system too old for pushes.
    Unsupported,
    NotAsked,
    /// Only the phone's settings can change this.
    Refused,
    /// Allowed, but this phone could not be subscribed.
    Failed,
    /// The backend has this phone's subscription.
    On,
}

#[derive(Clone, Copy)]
pub struct Notifications {
    pub status: RwSignal<Status>,
    pub busy: RwSignal<bool>,
}

impl Notifications {
    pub fn new() -> Self {
        Self {
            status: RwSignal::new(Status::Checking),
            busy: RwSignal::new(false),
        }
    }

    /// Looks again, and refreshes the subscription if notifications are allowed. Never
    /// asks the owner anything.
    pub fn refresh(self) {
        self.run(async || {});
    }

    /// Asks for permission. iPhones only show the question during a tap, so call this
    /// straight from one.
    pub fn allow(self) {
        if let Ok(answer) = Notification::request_permission() {
            // The permission itself is read afterwards.
            self.run(async || _ = JsFuture::from(answer).await);
        }
    }

    fn run(self, first: impl AsyncFnOnce() + 'static) {
        if self.busy.get_untracked() {
            return;
        }
        self.busy.set(true);
        spawn_local(async move {
            first().await;
            let status = match without_permission() {
                Some(status) => status,
                None => match subscribe().await {
                    Ok(()) => Status::On,
                    // The login is showing, and leads back here.
                    Err(ApiError::SignedOut) => Status::Checking,
                    Err(_) => Status::Failed,
                },
            };
            self.status.set(status);
            self.busy.set(false);
        });
    }
}

/// Why this phone can't be subscribed now, if so.
fn without_permission() -> Option<Status> {
    let has = |name: &str| Reflect::has(&window(), &name.into()).unwrap_or(false);
    if !(has("PushManager") && has("Notification")) {
        let is_installed = window()
            .match_media("(display-mode: standalone)")
            .is_ok_and(|query| query.is_some_and(|query| query.matches()));
        return Some(if is_installed {
            Status::Unsupported
        } else {
            Status::NotInstalled
        });
    }
    match Notification::permission() {
        NotificationPermission::Granted => None,
        NotificationPermission::Denied => Some(Status::Refused),
        _ => Some(Status::NotAsked),
    }
}

/// Gives the backend this phone's subscription, new or not: the phone may have changed it.
async fn subscribe() -> Result<(), ApiError> {
    let key = fetch_push_key().await?;
    let pushes = push_manager().await.map_err(|_| ApiError::Failed)?;
    let subscription = match subscribe_with(&pushes, &key).await {
        Ok(subscription) => subscription,
        Err(error) if is_for_another_key(&error) => replace_subscription(&pushes, &key)
            .await
            .map_err(|_| ApiError::Failed)?,
        Err(_) => return Err(ApiError::Failed),
    };
    save_subscription(&subscription).await
}

async fn push_manager() -> Result<PushManager, JsValue> {
    let ready = window().navigator().service_worker().ready()?;
    let registration = within_timeout(ready).await?;
    registration
        .unchecked_into::<ServiceWorkerRegistration>()
        .push_manager()
}

/// Gives the current subscription if there is one.
async fn subscribe_with(pushes: &PushManager, key: &str) -> Result<PushSubscription, JsValue> {
    let options = PushSubscriptionOptionsInit::new();
    options.set_user_visible_only(true);
    options.set_application_server_key(&key.into());
    let subscription = within_timeout(pushes.subscribe_with_options(&options)?).await?;
    Ok(subscription.unchecked_into())
}

/// Drops the current subscription, if there is one, and makes a new one.
async fn replace_subscription(
    pushes: &PushManager,
    key: &str,
) -> Result<PushSubscription, JsValue> {
    let current = within_timeout(pushes.get_subscription()?).await?;
    if let Ok(current) = current.dyn_into::<PushSubscription>() {
        within_timeout(current.unsubscribe()?).await?;
    }
    subscribe_with(pushes, key).await
}

/// The backend has another key once its storage has been deleted.
fn is_for_another_key(error: &JsValue) -> bool {
    error
        .dyn_ref::<DomException>()
        .is_some_and(|error| error.name() == "InvalidStateError")
}

async fn within_timeout(promise: Promise) -> Result<JsValue, JsValue> {
    let timeout = Promise::new(&mut |_, reject| {
        _ = window().set_timeout_with_callback_and_timeout_and_arguments_0(&reject, TIMEOUT_MS);
    });
    JsFuture::from(Promise::race(&js_sys::Array::of2(&promise, &timeout))).await
}
