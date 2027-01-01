//! The Durable Object that holds only the Invitations: who may sign in, and which object is theirs
//! (ADR-0003).
//!
//! The Host stands there too once they signed in, under the address in `HOST_EMAIL`. Nothing here
//! may reach a log or an address: neither what is stored, nor what is asked.

#[cfg(debug_assertions)]
use crate::debug;
use crate::{
    ask,
    auth::Caller,
    object::{self, ErasedBy},
    random_text,
};
use mavie_rules::{HostAction, address_to_invite, is_same_address};
use serde::{Deserialize, Serialize};
use worker::{
    DurableObject, Env, Method, Request, Response, Result, Stub, durable_object, wasm_bindgen,
};

const NAME: &str = "invitations";
const STORAGE_KEY: &str = "invitations";

const JOIN_PATH: &str = "/join";
const FORGET_PATH: &str = "/forget";
const LIST_PATH: &str = "/list";
const INVITE_PATH: &str = "/invite";
const END_PATH: &str = "/end";

/// A Google account that signs in.
#[derive(Serialize, Deserialize)]
pub struct Account {
    /// Stays, also if the address changes.
    pub id: String,
    /// Empty if Google didn't tell it.
    pub address: String,
    /// Whether Google knows that the address belongs to the account.
    pub is_verified: bool,
}

impl Account {
    pub fn has_address(&self, address: &str) -> bool {
        self.is_verified && is_same_address(&self.address, address)
    }
}

/// What is stored, as a list in JSON. It must stay readable.
#[derive(Serialize, Deserialize)]
struct Invitation {
    address: String,
    /// Once the account signed in. From then on, only its ID counts, not the address.
    joined: Option<Joined>,
}

#[derive(Serialize, Deserialize)]
struct Joined {
    account_id: String,
    /// The name of the owner's object.
    object: String,
}

#[derive(Serialize, Deserialize)]
struct Join {
    account: Account,
    is_host: bool,
}

/// Asks for the list, for an owner who may be the Host.
#[derive(Serialize, Deserialize)]
struct Look {
    object: String,
    /// What `HOST_EMAIL` says at this moment.
    host_address: String,
}

impl Look {
    /// `None` unless the owner who asks is the Host, which only the setting and this list tell. The
    /// Host's own line is left out.
    fn at(&self, all: &[Invitation]) -> Option<Vec<mavie_rules::Invitation>> {
        let is_host = |it: &Invitation| is_same_address(&it.address, &self.host_address);
        let is_asking = |it: &Invitation| {
            let joined = it.joined.as_ref();
            joined.is_some_and(|it| it.object == self.object)
        };
        all.iter().any(|it| is_host(it) && is_asking(it)).then(|| {
            let others = all.iter().rev().filter(|it| !is_host(it));
            let shown = others.map(|it| mavie_rules::Invitation {
                address: it.address.clone(),
                has_joined: it.joined.is_some(),
            });
            shown.collect()
        })
    }
}

/// The one list there is.
#[cfg_attr(not(debug_assertions), expect(unused_variables))]
pub fn list(req: &Request, env: &Env) -> Result<Stub> {
    let name = NAME;
    #[cfg(debug_assertions)]
    let name = &debug::list_name(req)?.unwrap_or(name.to_owned());
    env.durable_object("INVITATIONS")?.get_by_name(name)
}

/// The name of the owner's object, or nothing for an account that may not sign in.
pub async fn admit(
    env: &Env,
    list: &Stub,
    account: Account,
    is_host: bool,
) -> Result<Option<String>> {
    let join = Join { account, is_host };
    // An object that was erased never comes back, and its Invitation is over. So if that is still
    // in the list, it goes, and the second time finds a new object for the Host, and else none.
    for _ in 0..2 {
        let object: Option<String> = ask(list, JOIN_PATH, &join).await?;
        let Some(object) = object else {
            return Ok(None);
        };
        if object::begin(env, &object).await? {
            return Ok(Some(object));
        }
        forget(list, &object).await?;
    }
    Err("the owner's object is gone again".into())
}

/// Ends the Invitation of the owner with this object. Erase the object first: then nobody can get
/// in, whatever fails in between.
pub async fn forget(list: &Stub, object: &str) -> Result<()> {
    ask(list, FORGET_PATH, &object).await
}

/// Answers what only the Host may ask: a `GET` for the list, or a [`HostAction`], after which the
/// list follows too. Only addresses leave this file, never an ID or the name of an object.
pub async fn answer(mut req: Request, env: &Env, caller: Caller) -> Result<Response> {
    let list = &list(&req, env)?;
    let look = Look {
        object: caller.object,
        host_address: caller.host_address,
    };
    let Some(shown) = shown(list, &look).await? else {
        return Response::error("Only for the Host", 403);
    };
    // Erased, though the list doesn't know it yet (`forget`).
    if object::is_gone(env, &look.object).await? {
        return Response::error("The Host is gone", 410);
    }
    if req.method() == Method::Get {
        return Response::from_json(&shown);
    }
    match &req.json().await {
        Ok(HostAction::Invite(typed)) if let Some(address) = address_to_invite(typed) => {
            invite(env, list, address).await?;
        }
        // The Host erases their own data as any owner does, and stays in the list.
        Ok(HostAction::End(ended)) if !is_same_address(&ended.address, &look.host_address) => {
            let joined: Option<String> = ask(list, END_PATH, ended).await?;
            if let Some(object) = joined {
                object::erase(env, &object, ErasedBy::Host).await?;
                forget(list, &object).await?;
            }
        }
        _ => return Response::error("Unusable action", 400),
    }
    Response::from_json(&self::shown(list, &look).await?)
}

/// What the Host sees, the newest first, or `None` for anybody else.
async fn shown(list: &Stub, look: &Look) -> Result<Option<Vec<mavie_rules::Invitation>>> {
    ask(list, LIST_PATH, look).await
}

/// Twice is as good as once, also in other capitals. Whoever is gone but still in the list is
/// invited anew.
pub async fn invite(env: &Env, list: &Stub, address: &str) -> Result<()> {
    let joined = mavie_rules::Invitation {
        address: address.to_owned(),
        has_joined: true,
    };
    let object: Option<String> = ask(list, END_PATH, &joined).await?;
    if let Some(object) = object
        && object::is_gone(env, &object).await?
    {
        forget(list, &object).await?;
    }
    ask(list, INVITE_PATH, &address).await
}

#[durable_object]
pub struct Invitations {
    object: worker::State,
}

impl DurableObject for Invitations {
    fn new(object: worker::State, _env: Env) -> Self {
        Self { object }
    }

    /// Only asked by the functions above: no request from outside gets here. Nothing but storage is
    /// waited for between reading the list and writing it, so two requests at once can't both
    /// change the same one.
    async fn fetch(&self, mut req: Request) -> Result<Response> {
        match req.path().as_str() {
            JOIN_PATH => Response::from_json(&self.join(req.json().await?).await?),
            FORGET_PATH => {
                let object: String = req.json().await?;
                let mut all = self.load().await?;
                all.retain(|it| it.joined.as_ref().is_none_or(|it| it.object != object));
                Response::from_json(&self.save(&all).await?)
            }
            LIST_PATH => {
                let look: Look = req.json().await?;
                Response::from_json(&look.at(&self.load().await?))
            }
            END_PATH => {
                let ended = req.json().await?;
                Response::from_json(&self.end(&ended).await?)
            }
            INVITE_PATH => {
                let address: String = req.json().await?;
                let mut all = self.load().await?;
                if !all.iter().any(|it| is_same_address(&it.address, &address)) {
                    all.push(Invitation {
                        address,
                        joined: None,
                    });
                }
                Response::from_json(&self.save(&all).await?)
            }
            _ => Response::error("Not found", 404),
        }
    }
}

impl Invitations {
    /// Finds the account by its ID, or else an Invitation for its address that nobody accepted yet.
    /// The Host needs none.
    async fn join(&self, Join { account, is_host }: Join) -> Result<Option<String>> {
        let mut all = self.load().await?;
        let is_joined = |it: &Invitation| {
            let joined = it.joined.as_ref();
            joined.is_some_and(|it| it.account_id == account.id)
        };
        let is_waiting = |it: &Invitation| it.joined.is_none() && account.has_address(&it.address);
        let at = all.iter().position(is_joined);
        let at = match at.or_else(|| all.iter().position(is_waiting)) {
            Some(at) => at,
            None if is_host => {
                all.push(Invitation {
                    address: account.address.clone(),
                    joined: None,
                });
                all.len() - 1
            }
            None => return Ok(None),
        };
        let invitation = &mut all[at];
        if is_host {
            // It may have changed together with the setting, which is what tells the Host.
            invitation.address = account.address;
        }
        let object = match &invitation.joined {
            Some(joined) => joined.object.clone(),
            None => {
                let object = random_text()?;
                invitation.joined = Some(Joined {
                    account_id: account.id,
                    object: object.clone(),
                });
                object
            }
        };
        self.save(&all).await?;
        Ok(Some(object))
    }

    /// Ends an Invitation that still waits. If the owner joined, only the name of their object is
    /// given, because that goes first ([`forget`]). Nothing happens to one that has changed since
    /// the Host saw it.
    async fn end(&self, ended: &mavie_rules::Invitation) -> Result<Option<String>> {
        let mut all = self.load().await?;
        let at = all.iter().position(|it| {
            it.joined.is_some() == ended.has_joined && is_same_address(&it.address, &ended.address)
        });
        let Some(at) = at else {
            return Ok(None);
        };
        if let Some(joined) = &all[at].joined {
            return Ok(Some(joined.object.clone()));
        }
        all.remove(at);
        self.save(&all).await?;
        Ok(None)
    }

    async fn load(&self) -> Result<Vec<Invitation>> {
        let stored: Option<String> = self.object.storage().get(STORAGE_KEY).await?;
        Ok(stored.map_or(Ok(Vec::new()), |json| serde_json::from_str(&json))?)
    }

    async fn save(&self, all: &[Invitation]) -> Result<()> {
        let json = serde_json::to_string(all)?;
        self.object.storage().put(STORAGE_KEY, json).await
    }
}
