//! The Durable Object that holds only the Invitations: who may sign in, and which object is theirs
//! (ADR-0003).
//!
//! The Host stands there too once they signed in, under the address in `HOST_EMAIL`. Nothing here
//! may reach a log or an address: neither what is stored, nor what is asked.

#[cfg(debug_assertions)]
use crate::debug;
use crate::{ask, object, random_text};
use serde::{Deserialize, Serialize};
use worker::{DurableObject, Env, Request, Response, Result, Stub, durable_object, wasm_bindgen};

const NAME: &str = "invitations";
const STORAGE_KEY: &str = "invitations";

const JOIN_PATH: &str = "/join";
const FORGET_PATH: &str = "/forget";
#[cfg(debug_assertions)]
const INVITE_PATH: &str = "/invite";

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
        self.is_verified && self.address.eq_ignore_ascii_case(address)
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

/// Twice is as good as once, also in other capitals.
#[cfg(debug_assertions)]
pub async fn invite(list: &Stub, address: &str) -> Result<()> {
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
            #[cfg(debug_assertions)]
            INVITE_PATH => {
                let address: String = req.json().await?;
                let mut all = self.load().await?;
                if !all
                    .iter()
                    .any(|it| it.address.eq_ignore_ascii_case(&address))
                {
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

    async fn load(&self) -> Result<Vec<Invitation>> {
        let stored: Option<String> = self.object.storage().get(STORAGE_KEY).await?;
        Ok(stored.map_or(Ok(Vec::new()), |json| serde_json::from_str(&json))?)
    }

    async fn save(&self, all: &[Invitation]) -> Result<()> {
        let json = serde_json::to_string(all)?;
        self.object.storage().put(STORAGE_KEY, json).await
    }
}
