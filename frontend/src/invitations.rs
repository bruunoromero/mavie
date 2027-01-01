//! Where the Host invites people and takes their access away. Whether the owner is the Host is up
//! to the backend, which is asked each time a page opens that shows it.

use crate::{
    api::{ApiError, fetch_invitations, send_host_action},
    app::Backend,
    components::{
        ActionPair, QuietAction, SettingsAction, SettingsFooter, SettingsGroup, SettingsNav,
        SettingsSection,
    },
    confirmation::DeleteConfirmation,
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
    /// Goes off once the backend answered about an Invitation that was to end.
    ended: Trigger,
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
            ended: Trigger::new(),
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
            let is_answered = answer.is_ok();
            if action.is_some() && !is_answered {
                answer = fetch_invitations().await;
            }
            self.show(answer);
            if let Some(action) = action {
                self.settle(&action, is_answered);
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
                if !is_host && untrack(|| self.pages.current()) == Page::Invitations {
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

    /// `is_answered` is whether the backend took `action` for sure.
    fn settle(self, action: &HostAction, is_answered: bool) {
        let is_done = self.all.with_untracked(|all| {
            let all = all.as_ref()?;
            Some(action.is_done_in(all))
        });
        match (is_done, action) {
            (Some(true), HostAction::Invite(_)) => self.typed.set(String::new()),
            // The list leaves out only the Host, who needs no Invitation.
            (Some(false), HostAction::Invite(_)) if is_answered => {
                self.backend.problem.set(Some(Problem::InvitedThemselves));
            }
            (Some(false), _) => self.backend.problem.set(Some(Problem::NotSaved)),
            _ => {}
        }
        if let HostAction::End(_) = action {
            self.ended.notify();
        }
    }

    fn act(self, action: HostAction) {
        self.backend.forget_failed_action();
        self.run(Some(action));
    }

    fn invite(self) {
        let address = self.typed.with_untracked(|typed| usable(typed));
        if let Some(address) = address {
            self.act(HostAction::Invite(address));
        }
    }
}

fn usable(typed: &str) -> Option<String> {
    address_to_invite(typed).map(str::to_owned)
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
    let form_heading = NodeRef::<html::H2>::new();
    let list_heading = NodeRef::<html::H2>::new();
    // The buttons that had the focus went with the Invitation.
    Effect::new(move |was: Option<()>| {
        invitations.ended.track();
        if was.is_none() {
            return;
        }
        request_animation_frame(move || {
            let heading = if has_any.get_untracked() {
                list_heading
            } else {
                form_heading
            };
            if is_focus_lost()
                && let Some(heading) = heading.get_untracked()
            {
                focus(&heading);
            }
        });
    });
    let list = move || {
        view! {
            <SettingsSection title=t_string!(i18n, invitations.invited) heading=list_heading>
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
                <InviteForm invitations heading=form_heading />
                <Show when=move || has_any.get()>{list}</Show>
            </div>
        </Show>
    }
}

#[component]
fn InviteForm(invitations: Invitations, heading: NodeRef<html::H2>) -> impl IntoView {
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
    let is_usable = move || typed.with(|typed| usable(typed).is_some());
    // Once they seem to be done, and until they type on.
    let is_refused = RwSignal::new(false);
    let look = move || {
        is_refused
            .set(typed.with_untracked(|typed| !typed.trim().is_empty() && usable(typed).is_none()));
    };
    let invite = move || {
        look();
        invitations.invite();
    };
    let explanation = move || {
        let words = t_string!(i18n, invitations.unusable);
        let words = view! { <p class="pt-1 pb-1.5 text-pretty">{words}</p> };
        is_refused.get().then(|| words.into_any())
    };
    let cannot = move || !is_usable() || invitations.busy.get();
    let label = t_string!(i18n, invitations.address);
    view! {
        <SettingsSection title=t_string!(i18n, invitations.invite_somebody) heading>
            <SettingsGroup>
                <FieldRow label place explanation>
                    <input
                        node_ref=field
                        class="min-h-11 min-w-0 grow basis-60 rounded-full bg-sheet px-3.5 outline-offset-0 placeholder:text-ink/75"
                        type="email"
                        placeholder=t_string!(i18n, invitations.example)
                        aria-label=label
                        aria-invalid=move || is_refused.get().to_string()
                        autocomplete="off"
                        autocapitalize="none"
                        spellcheck="false"
                        enterkeyhint="done"
                        prop:value=typed.get_untracked()
                        on:input=move |event| {
                            typed.set(event_target_value(&event));
                            is_refused.set(false);
                        }
                        on:blur=move |_| look()
                        on:keydown=move |event| {
                            if event.key() == "Enter" && let Some(field) = field.get_untracked() {
                                _ = field.blur();
                                invite();
                            }
                        }
                    />
                </FieldRow>
                <SettingsAction
                    label=t_string!(i18n, invitations.invite)
                    is_tinted=true
                    on_tap=move |_| invite()
                    {..}
                    // Really disabled, it would lose the focus while it saves.
                    aria-disabled=move || cannot().to_string()
                    class=("aria-disabled:delay-0!", move || !is_usable())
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
    let copies = StoredValue::new(0);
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
        view! { <TakeAccess address=address.clone() invitations end=Callback::new(move |()| end()) /> }.into_any()
    } else {
        let cancel_of = t_string!(i18n, invitations.cancel_of, address = address.clone());
        let copy_of = t_string!(i18n, invitations.copy_of, address = address.clone());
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
                _ = copies.try_update_value(|copies| *copies += 1);
                let this = copies.try_get_value();
                let quiet = move || {
                    // The words about a later copy have their own time.
                    if copies.try_get_value() == this {
                        _ = copied.try_set(None);
                    }
                };
                set_timeout(quiet, SAID_FOR);
            });
        };
        view! {
            <ActionPair>
                <QuietAction
                    attr:aria-disabled=move || invitations.busy.get().to_string()
                    attr:aria-label=cancel_of
                    label=t_string!(i18n, invitations.cancel)
                    on_tap=move |_| end()
                />
                <QuietAction
                    attr:aria-label=copy_of
                    label=t_string!(i18n, invitations.copy)
                    on_tap=copy
                />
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
fn TakeAccess(address: String, invitations: Invitations, end: Callback<()>) -> impl IntoView {
    let i18n = use_i18n();
    let source = NodeRef::<html::Button>::new();
    let asks = RwSignal::new(false);
    view! {
        <div class="-mx-2.5 text-destructive">
            <QuietAction
                attr:aria-label=t_string!(i18n, invitations.take_access_of, address = address.clone())
                label=t_string!(i18n, invitations.take_access)
                on_tap=move |_| asks.set(true)
                {..}
                node_ref=source
            />
        </div>
        <DeleteConfirmation
            asks
            source
            title=t_string!(i18n, invitations.take_access_question, address)
            keep_label=t_string!(i18n, conflict.leave)
            delete_label=t_string!(i18n, invitations.take_access)
            busy=invitations.busy
            on_delete=end
        />
    }
}

fn is_focus_lost() -> bool {
    let active = document().active_element();
    active.is_none_or(|it| it.tag_name() == "BODY")
}
