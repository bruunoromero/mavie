//! Whether this phone gets pushes, and the way to turn them on.

use crate::{
    api::{ApiError, fetch_push_key, save_subscription},
    device::is_installed,
    service_worker::is_offered,
    storage::storage,
};
use js_sys::{Promise, Reflect};
use leptos::{
    prelude::*,
    task::spawn_local,
    wasm_bindgen::{JsCast, JsValue},
};
use mavie_rules::{Mood, Permission, PushInvitation};
use wasm_bindgen_futures::JsFuture;
use web_sys::{
    DomException, Notification, NotificationPermission, PushManager, PushSubscription,
    PushSubscriptionOptionsInit, ServiceWorkerRegistration,
};

/// The browser gives no limit of its own for these steps.
const TIMEOUT_MS: i32 = 15_000;
/// Kept on this device once it has been subscribed. A withdrawn permission looks the same
/// as one that was never given, so only this tells them apart.
const HAD_PUSHES: &str = "had_pushes";
/// Kept on this device once the owner said "not now" to the question on the home.
const PUT_OFF_PUSHES: &str = "put_off_pushes";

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

impl Status {
    /// `None` while unknown, and where pushes can't be asked for at all.
    pub fn permission(self) -> Option<Permission> {
        match self {
            Self::Checking | Self::NotInstalled | Self::Unsupported => None,
            Self::NotAsked => Some(Permission::NotAsked),
            Self::Refused => Some(Permission::Blocked),
            Self::Failed => Some(Permission::NotSubscribed),
            Self::On => Some(Permission::Subscribed),
        }
    }
}

#[derive(Clone, Copy)]
pub struct Notifications {
    pub status: RwSignal<Status>,
    pub busy: RwSignal<bool>,
    /// Whether the backend was just given a subscription, so that an older screen may be
    /// wrong about it.
    pub just_saved: RwSignal<bool>,
    put_off: RwSignal<bool>,
}

impl Notifications {
    pub fn new() -> Self {
        Self {
            status: RwSignal::new(Status::Checking),
            busy: RwSignal::new(false),
            just_saved: RwSignal::new(false),
            put_off: RwSignal::new(is_noted(PUT_OFF_PUSHES)),
        }
    }

    /// Whether to ask on the home for what `allow` does.
    pub fn is_invitation_due(self, mood: Mood, is_on_vacation: bool) -> bool {
        let put_off = self.put_off.get();
        self.status.get().permission().is_some_and(|permission| {
            let invitation = PushInvitation {
                permission,
                is_installed: is_installed(),
                had_pushes: had_pushes(),
                put_off,
                mood,
                is_on_vacation,
            };
            invitation.is_due()
        })
    }

    /// The owner said "not now".
    pub fn put_off(self) {
        note(PUT_OFF_PUSHES);
        self.put_off.set(true);
    }

    /// Looks again, and refreshes the subscription if notifications are allowed. Never
    /// asks the owner anything.
    pub fn refresh(self) {
        self.run(Subscribe::KeepCurrent, async || {});
    }

    /// Asks for permission. iPhones only show the question during a tap, so call this
    /// straight from one.
    pub fn allow(self) {
        self.ask_and_subscribe(Subscribe::KeepCurrent);
    }

    /// Replaces a subscription that no longer works. If it stops halfway, the next try or
    /// the next opening of the app does the rest. Call it straight from a tap too: the
    /// permission may be gone as well.
    pub fn repair(self) {
        self.ask_and_subscribe(Subscribe::Anew);
    }

    fn ask_and_subscribe(self, how: Subscribe) {
        // Without a question to show, this answers at once.
        if let Ok(answer) = Notification::request_permission() {
            // The permission itself is read afterwards.
            self.run(how, async || _ = JsFuture::from(answer).await);
        }
    }

    fn run(self, how: Subscribe, first: impl AsyncFnOnce() + 'static) {
        if self.busy.get_untracked() {
            return;
        }
        self.busy.set(true);
        spawn_local(async move {
            first().await;
            let status = match without_permission() {
                Some(status) => status,
                None => match subscribe(how).await {
                    Ok(()) => {
                        note(HAD_PUSHES);
                        self.just_saved.set(true);
                        Status::On
                    }
                    // A new screen will show the login, which leads back here.
                    Err(ApiError::SignedOut | ApiError::Gone | ApiError::AnotherOwner) => {
                        self.just_saved.set(true);
                        Status::Checking
                    }
                    Err(_) => Status::Failed,
                },
            };
            self.status.set(status);
            self.busy.set(false);
        });
    }
}

#[derive(Clone, Copy)]
enum Subscribe {
    KeepCurrent,
    Anew,
}

/// Whether this device was ever subscribed.
pub fn had_pushes() -> bool {
    is_noted(HAD_PUSHES)
}

fn is_noted(key: &str) -> bool {
    storage().is_some_and(|storage| matches!(storage.get_item(key), Ok(Some(_))))
}

fn note(key: &str) {
    if let Some(storage) = storage() {
        _ = storage.set_item(key, "yes");
    }
}

/// Ends the subscription and takes away the pushes that the phone still shows, which may have notes
/// in them. What doesn't work is left: the backend has forgotten this phone already.
pub async fn forget_phone() {
    if !is_offered() {
        return;
    }
    // Not `ready`, which waits for as long as there is no service worker.
    let registration = window().navigator().service_worker().get_registration();
    let Ok(registration) = within_timeout(registration).await else {
        return;
    };
    let Ok(registration) = registration.dyn_into::<ServiceWorkerRegistration>() else {
        return;
    };
    if let Ok(pushes) = registration.push_manager()
        && let Ok(current) = pushes.get_subscription()
        && let Ok(current) = within_timeout(current).await
        && let Ok(current) = current.dyn_into::<PushSubscription>()
        && let Ok(ending) = current.unsubscribe()
    {
        _ = within_timeout(ending).await;
    }
    if let Ok(shown) = registration.get_notifications()
        && let Ok(shown) = within_timeout(shown).await
    {
        for notification in js_sys::Array::from(&shown) {
            notification.unchecked_into::<Notification>().close();
        }
    }
}

/// Why this phone can't be subscribed now, if so.
fn without_permission() -> Option<Status> {
    let has = |name: &str| Reflect::has(&window(), &name.into()).unwrap_or(false);
    if !(has("PushManager") && has("Notification")) {
        return Some(if is_installed() {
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
async fn subscribe(how: Subscribe) -> Result<(), ApiError> {
    // First, so that without a connection nothing gets dropped.
    let key = fetch_push_key().await?;
    let pushes = push_manager().await.map_err(|_| ApiError::Failed)?;
    let subscription = match how {
        Subscribe::Anew => replace_subscription(&pushes, &key).await,
        Subscribe::KeepCurrent => match subscribe_with(&pushes, &key).await {
            Err(error) if is_for_another_key(&error) => replace_subscription(&pushes, &key).await,
            answer => answer,
        },
    }
    .map_err(|_| ApiError::Failed)?;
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
