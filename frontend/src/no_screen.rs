//! What there is to say while the backend has given no screen.

use crate::{
    api::{ApiError, LOGIN_URL},
    components::{MainAction, MainLink, Message, QuietAction, Spinner},
    device::Device,
    i18n::*,
    motion::Pose,
    problem::Problem,
    sign_in,
};
use js_sys::{Reflect, decode_uri_component};
use leptos::prelude::*;
use mavie_rules::{Mood, Sky, mood};

/// How Mavie waits for a screen. Trouble doesn't wake them.
pub fn waiting_pose(sky: Sky, problem: Option<Problem>) -> Pose {
    match mood(sky, false) {
        Mood::Asleep => Pose::Sleeping,
        _ if problem.is_some() => Pose::Sitting,
        _ => Pose::Standing,
    }
}

/// Loading, or why that didn't work. `problem` is one that leaves no screen, but not that
/// nobody is signed in: that is [`SignIn`].
#[component]
pub fn NoScreen(
    problem: Option<Problem>,
    #[prop(into)] busy: Signal<bool>,
    /// Loads the screen again.
    retry: Callback<()>,
) -> impl IntoView {
    let i18n = use_i18n();
    let Some((title, lead)) = problem.and_then(|problem| problem.words(i18n)) else {
        let title = view! {
            <span class="inline-flex items-center gap-3">
                <Spinner />
                {t_string!(i18n, loading)}
            </span>
        };
        return view! { <Message title /> }.into_any();
    };
    let label = t_string!(i18n, retry);
    let on_tap = move |_| retry.run(());
    // Without a connection the app keeps trying by itself.
    let action = if problem == Some(Problem::NoScreen(ApiError::Offline)) {
        // Each try would take the focus from a button that is really disabled.
        view! { <QuietAction attr:aria-disabled=move || busy.get().to_string() label on_tap /> }
            .into_any()
    } else {
        view! { <MainAction label disabled=busy on_tap /> }.into_any()
    };
    view! {
        <Message title lead=lead.into_any() is_alert=true>
            {action}
        </Message>
    }
    .into_any()
}

/// For whoever isn't signed in, also when the last login didn't work out.
///
/// The backend adds the reason to the address, in `protect` in `backend/src/auth/mod.rs`;
/// keep both ends the same.
#[component]
pub fn SignIn() -> impl IntoView {
    let i18n = use_i18n();
    let device = Device::this();
    match device {
        Device::IPhone => return view! { <Install /> }.into_any(),
        Device::Android => {
            let title = t_string!(i18n, login.title);
            let lead = t_string!(i18n, login.only_on_iphone).into_any();
            return view! { <Message title lead /> }.into_any();
        }
        Device::Installed | Device::Computer => {}
    }
    let (title, lead, is_alert) = match window().location().search().as_deref() {
        Ok("?login=refused") => (
            t_string!(i18n, login.refused.title),
            match refused_address() {
                Some(address) => t_string!(i18n, login.refused.lead_with_address, address),
                None => t_string!(i18n, login.refused.lead).into(),
            },
            true,
        ),
        Ok("?login=failed") => (
            t_string!(i18n, login.failed.title),
            t_string!(i18n, login.failed.lead).into(),
            true,
        ),
        // Both from `leave_phone` in app.rs.
        Ok("?login=deleted") => (
            t_string!(i18n, account.deleted.title),
            t_string!(i18n, account.deleted.lead).into(),
            true,
        ),
        Ok("?login=ended") => (
            t_string!(i18n, account.ended.title),
            t_string!(i18n, account.ended.lead).into(),
            true,
        ),
        _ => (
            t_string!(i18n, login.title),
            t_string!(i18n, login.lead).into(),
            false,
        ),
    };
    view! {
        <Message title lead=lead.into_any() is_alert>
            <MainLink label=t_string!(i18n, login.button) href=LOGIN_URL on:click=sign_in::leave />
            {(device == Device::Computer)
                .then(|| view! { <p class="text-pretty">{t_string!(i18n, login.better_on_iphone)}</p> })}
        </Message>
    }
    .into_any()
}

/// How to add Mavie to the Home Screen, in words that fit any browser of an iPhone.
#[component]
fn Install() -> impl IntoView {
    let i18n = use_i18n();
    let title = t_string!(i18n, login.title);
    let lead = t_string!(i18n, login.install.lead).into_any();
    let steps = [
        t_string!(i18n, login.install.share),
        t_string!(i18n, login.install.add),
        t_string!(i18n, login.install.confirm),
        t_string!(i18n, login.install.open),
    ];
    view! {
        <Message title lead>
            <ol class="grid list-decimal gap-2 pl-6 text-pretty">
                {steps.map(|step| view! { <li>{step}</li> }).collect_view()}
            </ol>
            <p class="text-pretty">{t_string!(i18n, login.install.elsewhere)}</p>
        </Message>
    }
}

/// The address of the account that was refused a moment ago. The backend gives it in a cookie, in
/// `backend/src/auth/cookies.rs`; keep both ends the same.
fn refused_address() -> Option<String> {
    let cookies = Reflect::get(&document(), &"cookie".into()).ok()?;
    let cookies = cookies.as_string()?;
    let mut all = cookies.split("; ");
    let address = all.find_map(|it| it.strip_prefix("__Host-mavie-refused="))?;
    let address = String::from(decode_uri_component(address).ok()?);
    (!address.is_empty()).then_some(address)
}
