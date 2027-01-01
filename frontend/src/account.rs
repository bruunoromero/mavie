//! Where the owner deletes their account, and all that they stored.

use crate::{
    app::Backend,
    components::{SettingsAction, SettingsGroup, SettingsNav, Spinner},
    confirmation::DeleteConfirmation,
    i18n::*,
    invitations::Invitations,
    pages::Pages,
};
use leptos::{html, prelude::*};
use mavie_rules::Page;

/// The way there, last in the settings.
#[component]
pub fn AccountNav(pages: Pages) -> impl IntoView {
    let i18n = use_i18n();
    view! {
        <div class="mt-4">
            <SettingsGroup>
                <SettingsNav
                    label=t_string!(i18n, account.delete)
                    on_tap=move |_| pages.open(Page::DeleteAccount)
                />
            </SettingsGroup>
        </div>
    }
}

/// The page. It says what goes, and its button still asks.
#[component]
pub fn DeleteAccount(backend: Backend, invitations: Invitations) -> impl IntoView {
    let i18n = use_i18n();
    invitations.load();
    let source = NodeRef::<html::Button>::new();
    let asks = RwSignal::new(false);
    // The Host needs no Invitation.
    let coming_back = move || {
        if invitations.is_host() {
            t_string!(i18n, account.host_comes_back)
        } else {
            t_string!(i18n, account.coming_back)
        }
    };
    let is_deleting = RwSignal::new(false);
    let is_waiting = Signal::derive(move || backend.busy.get());
    view! {
        <div class="grid shrink-0 gap-3 text-pretty">
            <p class="text-lead">{t_string!(i18n, account.what_goes)}</p>
            <p>{coming_back}</p>
            <p>{t_string!(i18n, account.leftovers)}</p>
            <div class="mt-4">
                <SettingsGroup>
                    <SettingsAction
                        label=t_string!(i18n, account.delete_all)
                        is_destructive=true
                        disabled=is_waiting
                        on_tap=move |_| asks.set(true)
                        {..}
                        node_ref=source
                    />
                </SettingsGroup>
            </div>
            <p role="status" class="flex items-center gap-3 px-inset">
                <Show when=move || is_deleting.get() && is_waiting.get()>
                    <Spinner />
                    {t_string!(i18n, account.deleting)}
                </Show>
            </p>
        </div>
        <DeleteConfirmation
            asks
            source
            title=t_string!(i18n, account.question)
            keep_label=t_string!(i18n, conflict.leave)
            delete_label=t_string!(i18n, account.delete_for_good)
            busy=backend.busy
            on_delete=move |()| {
                is_deleting.set(true);
                backend.delete_account();
            }
        />
    }
}
