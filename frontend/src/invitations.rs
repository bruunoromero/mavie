//! Where the Host invites people and takes their access away. Whether the owner is the Host is up
//! to the backend, which is asked each time a page opens that shows it.

use crate::{
    api::{ApiError, fetch_invitations, send_host_action},
    app::Backend,
    components::{
        ActionPair, QuietAction, SettingsAction, SettingsFooter, SettingsGroup, SettingsNav,
        SettingsSection,
    },
    confirmation::{Confirmation, ConfirmationButton},
    fuel_editor::focus,
    i18n::*,
    no_screen::NoScreen,
    note_menu::write_to_clipboard,
    pages::Pages,
    problem::Problem,
    setting_fields::FieldRow,
};
use leptos::{html, prelude::*, task::spawn_local};
use mavie_rules::{HostAction, Invitation, Page, address_to_invite};
use std::time::Duration;
use wasm_bindgen_futures::JsFuture;

/// How long Mavie says that an Invitation was copied.
const SAID_FOR: Duration = Duration::from_secs(5);

/// What the Host sees, and what they are typing. It outlives the page.
#[derive(Clone, Copy)]
pub struct Invitations {
    /// `None` while unknown, and for anybody but the Host.
    all: RwSignal<Option<Vec<Invitation>>>,
    typed: RwSignal<String>,
    busy: RwSignal<bool>,
    /// Why there is no list.
    failed: RwSignal<Option<Problem>>,
    backend: Backend,
    pages: Pages,
}

impl Invitations {
    pub fn new(backend: Backend, pages: Pages) -> Self {
        Self {
            all: RwSignal::new(None),
            typed: RwSignal::new(String::new()),
            busy: RwSignal::new(false),
            failed: RwSignal::new(None),
            backend,
            pages,
        }
    }

    /// Whether the owner is known to be the Host.
    pub fn is_host(self) -> bool {
        self.all.with(Option::is_some)
    }

    /// Whether a reload would lose what was typed, or what is on its way.
    pub fn is_unfinished(self) -> bool {
        self.typed.with(|typed| !typed.is_empty()) | self.busy.get()
    }

    /// Call it when a page opens that depends on it.
    pub fn load(self) {
        self.run(None);
    }

    fn run(self, action: Option<HostAction>) {
        if self.busy.get_untracked() {
            return;
        }
        self.busy.set(true);
        spawn_local(async move {
            let mut answer = match &action {
                Some(action) => send_host_action(action).await,
                None => fetch_invitations().await,
            };
            // Only the answer may have got lost. The list tells.
            if action.is_some() && answer.is_err() {
                answer = fetch_invitations().await;
            }
            self.show(answer);
            if let Some(action) = action {
                self.settle(&action);
            }
            self.busy.set(false);
        });
    }

    fn show(self, answer: Result<Option<Vec<Invitation>>, ApiError>) {
        self.failed.set(None);
        match answer {
            Ok(all) => {
                let is_host = all.is_some();
                self.all.set(all);
                if !is_host && self.pages.current.get_untracked() == Page::Invitations {
                    self.pages.replace(Page::Settings);
                }
            }
            // The next screen says so.
            Err(ApiError::SignedOut | ApiError::Gone | ApiError::AnotherOwner) => {
                self.backend.ask(None);
            }
            Err(error) => {
                self.all.set(None);
                self.failed.set(Some(Problem::NoScreen(error)));
            }
        }
    }

    fn settle(self, action: &HostAction) {
        let is_done = self.all.with_untracked(|all| {
            let all = all.as_ref()?;
            Some(action.is_done_in(all))
        });
        match (is_done, action) {
            (Some(true), HostAction::Invite(_)) => self.typed.set(String::new()),
            (Some(false), _) => self.backend.problem.set(Some(Problem::NotSaved)),
            _ => {}
        }
    }

    fn act(self, action: HostAction) {
        self.backend.forget_failed_action();
        self.run(Some(action));
    }

    fn invite(self) {
        let address = self
            .typed
            .with_untracked(|typed| address_to_invite(typed).map(str::to_owned));
        if let Some(address) = address {
            self.act(HostAction::Invite(address));
        }
    }
}

/// The way there, which only the Host sees.
#[component]
pub fn InvitationsNav(invitations: Invitations) -> impl IntoView {
    let i18n = use_i18n();
    let pages = invitations.pages;
    invitations.load();
    let is_host = Memo::new(move |_| invitations.is_host());
    view! {
        <Show when=move || is_host.get()>
            <div class="mt-4">
                <SettingsGroup>
                    <SettingsNav
                        label=t_string!(i18n, invitations.title)
                        on_tap=move |_| pages.open(Page::Invitations)
                    />
                </SettingsGroup>
            </div>
        </Show>
    }
}

/// The page.
#[component]
pub fn InvitationsPage(invitations: Invitations) -> impl IntoView {
    let i18n = use_i18n();
    let Invitations {
        all, busy, failed, ..
    } = invitations;
    invitations.load();
    let is_host = Memo::new(move |_| invitations.is_host());
    let retry = Callback::new(move |()| invitations.load());
    let has_any = Memo::new(move |_| all.with(|all| all.as_ref().is_some_and(|it| !it.is_empty())));
    let list = move || {
        view! {
            <SettingsSection title=t_string!(i18n, invitations.invited)>
                <ul class="grouped-list overflow-hidden rounded-group bg-card">
                    <For
                        each=move || all.get().unwrap_or_default()
                        key=Invitation::clone
                        let:invitation
                    >
                        <Invited invitation invitations />
                    </For>
                </ul>
            </SettingsSection>
        }
    };
    view! {
        <Show
            when=move || is_host.get()
            fallback=move || view! { {move || view! { <NoScreen problem=failed.get() busy retry /> }} }
        >
            <div class="grid shrink-0 grid-cols-1 gap-3">
                <InviteForm invitations />
                <Show when=move || has_any.get()>{list}</Show>
            </div>
        </Show>
    }
}

#[component]
fn InviteForm(invitations: Invitations) -> impl IntoView {
    let i18n = use_i18n();
    let typed = invitations.typed;
    let field = NodeRef::<html::Input>::new();
    let place = NodeRef::<html::Div>::new();
    // Only ever emptied from here: anything else would disturb whoever types.
    Effect::new(move |_| {
        if typed.with(String::is_empty)
            && let Some(field) = field.get()
        {
            field.set_value("");
        }
    });
    let is_usable = move || typed.with(|typed| address_to_invite(typed).is_some());
    let cannot = Signal::derive(move || !is_usable() || invitations.busy.get());
    let label = t_string!(i18n, invitations.address);
    view! {
        <SettingsSection title=t_string!(i18n, invitations.invite_somebody)>
            <SettingsGroup>
                <FieldRow label place explanation=|| None>
                    <input
                        node_ref=field
                        class="min-h-11 min-w-0 grow basis-60 rounded-full bg-sheet px-3.5 outline-offset-0"
                        type="email"
                        aria-label=label
                        autocomplete="off"
                        autocapitalize="none"
                        spellcheck="false"
                        enterkeyhint="done"
                        prop:value=typed.get_untracked()
                        on:input=move |event| typed.set(event_target_value(&event))
                        on:keydown=move |event| {
                            if event.key() == "Enter" && let Some(field) = field.get_untracked() {
                                _ = field.blur();
                                invitations.invite();
                            }
                        }
                    />
                </FieldRow>
                <SettingsAction
                    label=t_string!(i18n, invitations.invite)
                    is_tinted=true
                    disabled=cannot
                    on_tap=move |_| invitations.invite()
                />
            </SettingsGroup>
            <SettingsFooter text=t_string!(i18n, invitations.intro) />
        </SettingsSection>
    }
}

/// One person, and what can be done.
#[component]
fn Invited(invitation: Invitation, invitations: Invitations) -> impl IntoView {
    let i18n = use_i18n();
    let Invitation {
        address,
        has_joined,
    } = invitation.clone();
    let copied = RwSignal::new(None::<bool>);
    let status = move || match copied.get() {
        Some(true) => t_string!(i18n, invitations.copied),
        Some(false) => t_string!(i18n, invitations.not_copied),
        None if has_joined => t_string!(i18n, invitations.joined),
        None => t_string!(i18n, invitations.waiting),
    };
    let end = {
        let invitation = invitation.clone();
        move || invitations.act(HostAction::End(invitation.clone()))
    };
    let actions = if has_joined {
        view! { <TakeAccess invitations end=Callback::new(move |()| end()) /> }.into_any()
    } else {
        let address = address.clone();
        let copy = move |_| {
            let link = window().location().origin().unwrap_or_default();
            // Browsers only allow it during the tap itself.
            let copying = write_to_clipboard(&t_string!(
                i18n,
                invitations.message,
                address = address.clone(),
                link
            ));
            spawn_local(async move {
                let is_copied = match copying {
                    Some(copying) => JsFuture::from(copying).await.is_ok(),
                    None => false,
                };
                _ = copied.try_set(Some(is_copied));
                set_timeout(move || _ = copied.try_set(None), SAID_FOR);
            });
        };
        view! {
            <ActionPair>
                <QuietAction
                    attr:aria-disabled=move || invitations.busy.get().to_string()
                    label=t_string!(i18n, invitations.cancel)
                    on_tap=move |_| end()
                />
                <QuietAction label=t_string!(i18n, invitations.copy) on_tap=copy />
            </ActionPair>
        }
        .into_any()
    };
    view! {
        <li class="list-row grid gap-2 pb-3">
            <div>
                <p class="font-medium wrap-anywhere">{address}</p>
                <p role="status" class="text-small text-pretty opacity-80">
                    {status}
                </p>
            </div>
            {actions}
        </li>
    }
}

/// Asks first, because all that the person stored goes with it.
#[component]
fn TakeAccess(invitations: Invitations, end: Callback<()>) -> impl IntoView {
    let i18n = use_i18n();
    let source = NodeRef::<html::Button>::new();
    let asks = RwSignal::new(false);
    Effect::new(move |_| {
        if invitations.pages.current() != Page::Invitations {
            asks.set(false);
        }
    });
    let keep = move |()| {
        asks.set(false);
        if let Some(source) = source.get_untracked() {
            focus(&source);
        }
    };
    let take = move |_| {
        // The question stays while something else is on its way, or the tap would get lost.
        if !invitations.busy.get_untracked() {
            asks.set(false);
            end.run(());
        }
    };
    view! {
        <div class="-mx-2.5 text-destructive">
            <QuietAction
                label=t_string!(i18n, invitations.take_access)
                on_tap=move |_| asks.set(true)
                {..}
                node_ref=source
            />
        </div>
        <Confirmation
            open=asks
            source
            title=t_string!(i18n, invitations.take_access_question)
            go_on_label=t_string!(i18n, conflict.leave)
            on_go_on=keep
        >
            <ConfirmationButton
                label=t_string!(i18n, invitations.take_access)
                is_destructive=true
                on_tap=take
            />
        </Confirmation>
    }
}
