//! What there is to say while the backend has given no screen.

use crate::{
    api::{ApiError, LOGIN_URL},
    components::{MainAction, MainLink, Message, QuietAction, Spinner},
    device::Device,
    i18n::*,
    motion::Pose,
    note_menu::write_to_clipboard,
    problem::Problem,
    sign_in,
};
use js_sys::{Reflect, decode_uri_component};
use leptos::{prelude::*, task::spawn_local};
use mavie_rules::{Mood, Sky, mood};
use wasm_bindgen_futures::JsFuture;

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
        Device::Safari => return view! { <Install /> }.into_any(),
        Device::OtherOnIPhone => return view! { <OpenInSafari /> }.into_any(),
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

/// How to add Mavie to the Home Screen from Safari. All steps stand on one page, because the
/// phone's own sheet soon covers a part of it.
#[component]
fn Install() -> impl IntoView {
    let i18n = use_i18n();
    let title = t_string!(i18n, login.title);
    let lead = t_string!(i18n, login.install.lead).into_any();
    let drawing = |lines: &'static str| {
        view! {
            <svg
                class="size-6.5 fill-none stroke-current"
                viewBox="0 0 24 24"
                stroke-width="2"
                stroke-linecap="round"
                stroke-linejoin="round"
            >
                <path d=lines />
            </svg>
        }
        .into_any()
    };
    let steps = [
        (
            drawing(
                "M4.5 12a.5 .5 0 1 0 1 0a.5 .5 0 1 0 -1 0M11.5 12a.5 .5 0 1 0 1 0a.5 .5 0 1 0 -1 0M18.5 12a.5 .5 0 1 0 1 0a.5 .5 0 1 0 -1 0",
            ),
            t_string!(i18n, login.install.more),
            t_string!(i18n, login.install.more_detail),
        ),
        (
            drawing("M12 15V3M8 7l4-4 4 4M8 11H5v10h14V11h-3"),
            t_string!(i18n, login.install.share),
            t_string!(i18n, login.install.share_detail),
        ),
        (
            drawing(
                "M7 4h10a3 3 0 0 1 3 3v10a3 3 0 0 1 -3 3h-10a3 3 0 0 1 -3 -3v-10a3 3 0 0 1 3 -3zM12 8v8M8 12h8",
            ),
            t_string!(i18n, login.install.add),
            t_string!(i18n, login.install.add_detail),
        ),
        (
            view! { <img class="size-full" src="/icons/icon-180.png" alt="" /> }.into_any(),
            t_string!(i18n, login.install.confirm),
            t_string!(i18n, login.install.confirm_detail),
        ),
    ];
    view! {
        <Message title lead>
            <ol class="grid gap-3">
                {steps
                    .map(|(picture, step, detail)| {
                        view! {
                            <li class="flex items-center gap-3">
                                <span
                                    class="grid size-12 shrink-0 place-items-center overflow-hidden rounded-card bg-card"
                                    aria-hidden="true"
                                >
                                    {picture}
                                </span>
                                <span class="min-w-0 text-pretty">
                                    <span class="block font-semibold">{step}</span>
                                    " "
                                    <span class="block text-small">{detail}</span>
                                </span>
                            </li>
                        }
                    })
                    .collect_view()}
            </ol>
            <p class="text-small text-pretty">{t_string!(i18n, login.install.elsewhere)}</p>
        </Message>
    }
}

/// For the other browsers of an iPhone, where the steps may not work.
#[component]
fn OpenInSafari() -> impl IntoView {
    let i18n = use_i18n();
    let title = t_string!(i18n, login.in_safari.title);
    let lead = t_string!(i18n, login.in_safari.lead).into_any();
    let is_copied = RwSignal::new(None::<bool>);
    let copy = move |_| {
        let link = window().location().origin().unwrap_or_default();
        // Browsers only allow it during the tap itself.
        let copying = write_to_clipboard(&link);
        spawn_local(async move {
            let done = match copying {
                Some(copying) => JsFuture::from(copying).await.is_ok(),
                None => false,
            };
            _ = is_copied.try_set(Some(done));
        });
    };
    view! {
        <Message title lead>
            <MainAction label=t_string!(i18n, login.in_safari.copy) on_tap=copy />
            <p role="status" class="text-center text-pretty">
                {move || {
                    is_copied
                        .get()
                        .map(|is_copied| {
                            if is_copied {
                                t_string!(i18n, login.in_safari.copied)
                            } else {
                                t_string!(i18n, login.in_safari.not_copied)
                            }
                        })
                }}
            </p>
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
