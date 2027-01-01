//! The Durable Object of one owner, with their state, alarm and push key (ADR-0003).
//!
//! It lives from the owner's first sign-in ([`begin`]) until it is erased ([`erase`]), and answers
//! nothing before and after. What is stored under [`STORAGE_KEY`] is there exactly as long. So
//! whatever writes must have loaded that first, and wait for nothing but storage in between:
//! while an object waits for storage, no other request gets in, also not the one that erases it.

#[cfg(debug_assertions)]
use crate::debug;
use crate::push::{NotSent, public_key, save_subscription, send};
use crate::{ask, usage};
use jiff::{Timestamp, Zoned, tz::TimeZone};
use mavie_rules::{Action, Event, Outcome, State, UsageEvent, handle, screen};
use serde::{Deserialize, Serialize};
use std::time::Duration;
use worker::{
    Date, DurableObject, Env, Error, Method, Request, Response, Result, Stub, console_error,
    console_log, durable_object, wasm_bindgen,
};

/// Carries the phone's time zone as an IANA name, on every request.
const TIME_ZONE_HEADER: &str = "Time-Zone";
/// Until the phone names one.
const UTC: &str = "UTC";
const STORAGE_KEY: &str = "mavie";
/// All that is left in an object that was erased, so that nothing brings it back to life.
const GONE: &str = "gone";

const BEGIN_PATH: &str = "/begin";
const IS_GONE_PATH: &str = "/is-gone";
const ERASE_PATH: &str = "/erase";

/// What is stored, as JSON. It must stay readable, like [`State`].
#[derive(Serialize, Deserialize)]
struct Stored {
    /// The time zone the phone last acted from, for when the alarm fires without it.
    time_zone: String,
    state: State,
}

/// The object with this name, which must come from a verified session or the Invitations.
pub fn of(env: &Env, name: &str) -> Result<Stub> {
    env.durable_object("OWNERS")?.get_by_name(name)
}

/// Lets an owner in, also if they were there before. `false` if they are gone.
pub async fn begin(env: &Env, name: &str) -> Result<bool> {
    ask(&of(env, name)?, BEGIN_PATH, &()).await
}

/// Whether the owner who was there is erased.
pub async fn is_gone(env: &Env, name: &str) -> Result<bool> {
    ask(&of(env, name)?, IS_GONE_PATH, &()).await
}

/// Erases all that the owner stored, with their alarm and their phone. Every request with their
/// session is refused from then on. If it fails, try again: twice is as good as once. Then end the
/// Invitation, with `forget` in `invitations.rs`.
pub async fn erase(env: &Env, name: &str, by: ErasedBy) -> Result<()> {
    ask(&of(env, name)?, ERASE_PATH, &by).await
}

#[derive(Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum ErasedBy {
    Owner,
    /// Nothing is measured then: an event at that very moment would tell the Host whose it is.
    Host,
}

#[durable_object]
pub struct Owner {
    object: worker::State,
    env: Env,
}

impl DurableObject for Owner {
    fn new(object: worker::State, env: Env) -> Self {
        Self { object, env }
    }

    async fn fetch(&self, mut req: Request) -> Result<Response> {
        match req.path().as_str() {
            BEGIN_PATH => Response::from_json(&self.begin().await?),
            IS_GONE_PATH => Response::from_json(&self.is_gone().await?),
            ERASE_PATH => Response::from_json(&self.erase(req.json().await?).await?),
            _ => match self.answer(req).await? {
                Some(answer) => Ok(answer),
                // Only a signed session gets here, so nobody else learns that somebody is gone.
                None if self.is_gone().await? => Response::error("The owner is gone", 410),
                None => Response::error("No owner", 401),
            },
        }
    }

    async fn alarm(&self) -> Result<Response> {
        if let Some(Stored { time_zone, state }) = self.load().await? {
            self.apply(state, &self.now_in(&time_zone).await?, Event::AlarmFired)
                .await?;
        }
        Response::empty()
    }
}

impl Owner {
    async fn begin(&self) -> Result<bool> {
        if self.is_gone().await? {
            return Ok(false);
        }
        let storage = self.object.storage();
        if storage.get::<String>(STORAGE_KEY).await?.is_none() {
            let json = serde_json::to_string(&Stored {
                time_zone: UTC.to_owned(),
                state: State::of_new_owner(),
            })?;
            storage.put(STORAGE_KEY, json).await?;
        }
        Ok(true)
    }

    async fn is_gone(&self) -> Result<bool> {
        Ok(self.object.storage().get::<bool>(GONE).await?.is_some())
    }

    async fn erase(&self, by: ErasedBy) -> Result<()> {
        let storage = self.object.storage();
        // The ID of the events is erased as well.
        let last = match by {
            ErasedBy::Owner => self.last_usage().await,
            ErasedBy::Host => Ok(Default::default()),
        };
        // The alarm goes with it.
        storage.delete_all().await?;
        storage.put(GONE, true).await?;
        note_failure(last.and_then(|(id, events)| usage::write(&self.env, &id, &events)));
        Ok(())
    }

    /// What is to be written down once the object is erased. Twice is harmless: nothing is left
    /// then that anything could follow from.
    async fn last_usage(&self) -> Result<(String, Vec<UsageEvent>)> {
        let Some(Stored { time_zone, state }) = self.load().await? else {
            return Ok(Default::default());
        };
        let now = self.now_in(&time_zone).await?;
        let events = handle(state, &now, Event::AccountDeleted).usage;
        Ok((usage::id(&self.object.storage()).await?, events))
    }

    /// `None` if the object has no living owner.
    async fn answer(&self, mut req: Request) -> Result<Option<Response>> {
        let time_zone = req.headers().get(TIME_ZONE_HEADER)?.unwrap_or_default();
        let Ok(now) = self.now_in(&time_zone).await else {
            return Response::error("Missing or unknown time zone", 400).map(Some);
        };

        let state = match (req.method(), req.path().as_str()) {
            (Method::Get, "/api/screen") => {
                let Some(stored) = self.load().await? else {
                    return Ok(None);
                };
                stored.state
            }
            // The same screen, for an owner who just opened the app.
            (Method::Post, "/api/screen") => {
                let Some(state) = self.opened(&now).await? else {
                    return Ok(None);
                };
                state
            }
            (Method::Post, "/api/actions") => {
                let action = req.json::<Action>().await;
                let Some(stored) = self.load().await? else {
                    return Ok(None);
                };
                let Ok(action) = action else {
                    return Response::error("Unknown action", 400).map(Some);
                };
                self.apply(stored.state, &now, Event::Owner(action)).await?
            }
            // Not a `GET`, because the first request makes the key.
            (Method::Post, "/api/push/key") => {
                if self.load().await?.is_none() {
                    return Ok(None);
                }
                return Response::ok(public_key(&self.object.storage()).await?).map(Some);
            }
            (Method::Post, "/api/push/subscription") => {
                let app = req.url()?.origin().ascii_serialization();
                let subscription = req.json().await;
                let Some(stored) = self.load().await? else {
                    return Ok(None);
                };
                let saved = match subscription {
                    Ok(subscription) => {
                        save_subscription(&self.object.storage(), subscription, app).await?
                    }
                    Err(_) => None,
                };
                let Some(subscription) = saved else {
                    return Response::error("Unusable subscription", 400).map(Some);
                };
                self.record(stored.state, &now, Event::PhoneSaved(subscription))
                    .await?;
                return Response::empty().map(Some);
            }
            #[cfg(debug_assertions)]
            (Method::Get, debug::STATE_PATH) => {
                let Some(stored) = self.load().await? else {
                    return Ok(None);
                };
                return Response::from_json(&stored.state).map(Some);
            }
            #[cfg(debug_assertions)]
            (Method::Post, debug::SETUP_PATH) => {
                let setup = req.json::<debug::Setup>().await;
                let Some(stored) = self.load().await? else {
                    return Ok(None);
                };
                let Ok(setup) = setup else {
                    return Response::error(debug::UNREADABLE, 400).map(Some);
                };
                if let Some(now) = setup.now {
                    debug::set_clock(&self.object.storage(), now).await?;
                }
                let state = setup.state.unwrap_or(stored.state);
                // As if the time had passed: what is due by now happens.
                let now = self.now_in(&time_zone).await?;
                let state = self.apply(state, &now, Event::AlarmFired).await?;
                return Response::from_json(&screen(&state, &now)).map(Some);
            }
            _ => return Response::error("Not found", 404).map(Some),
        };
        Response::from_json(&screen(&state, &now)).map(Some)
    }

    async fn now_in(&self, time_zone: &str) -> Result<Zoned> {
        let error = |error: jiff::Error| Error::RustError(error.to_string());
        let now = Date::now().as_millis() as i64;
        #[cfg(debug_assertions)]
        let now = now + debug::clock_ahead_ms(&self.object.storage()).await?;
        let now = Timestamp::from_millisecond(now).map_err(error)?;
        Ok(now.to_zoned(TimeZone::get(time_zone).map_err(error)?))
    }

    /// `None` if the object has no living owner.
    async fn load(&self) -> Result<Option<Stored>> {
        let stored: Option<String> = self.object.storage().get(STORAGE_KEY).await?;
        Ok(stored.map(|json| serde_json::from_str(&json)).transpose()?)
    }

    /// Runs one event through the rules and carries out what they decide. The state is
    /// saved before anything is sent, so that a repeated event can't send it again. A push that
    /// fails is only logged: an error would repeat the alarm, and by then the push is no longer
    /// due.
    async fn apply(&self, state: State, now: &Zoned, event: Event) -> Result<State> {
        let outcome = self.record(state, now, event).await?;

        for push in outcome.pushes {
            let sent = send(&self.object.storage(), &push).await;
            match &sent {
                Ok(()) => {}
                // Nothing is wrong, and most browser checks are such an owner.
                Err(reason @ NotSent::NoPhone) => console_log!("Push not sent: {reason}"),
                Err(reason) => console_error!("Push not sent: {reason}"),
            }
            let event = match sent {
                Ok(()) => Event::PushTaken,
                Err(NotSent::Gone(subscription)) => Event::PhoneGone(subscription),
                Err(_) => continue,
            };
            // Other requests may have changed the state while this waited, or erased it.
            let Some(Stored { time_zone, state }) = self.load().await? else {
                break;
            };
            let now = self.now_in(&time_zone).await?;
            self.record(state, &now, event).await?;
        }
        Ok(outcome.state)
    }

    /// Opening the app happens often and mostly changes nothing. Then nothing is written, and
    /// the alarm is still the right one, because it follows from the state. An opening never
    /// brings pushes, so there are none to send.
    async fn opened(&self, now: &Zoned) -> Result<Option<State>> {
        let Some(before) = self.load().await? else {
            return Ok(None);
        };
        let json = serde_json::to_string(&before)?;
        let outcome = handle(before.state, now, Event::AppOpened);
        if to_store(&outcome, now)? != json {
            self.save(&outcome, now).await?;
        }
        Ok(Some(outcome.state))
    }

    /// Runs one event through the rules, saves the state and sets the alarm. Sending the
    /// pushes is left to the caller.
    async fn record(&self, state: State, now: &Zoned, event: Event) -> Result<Outcome> {
        let outcome = handle(state, now, event);
        self.save(&outcome, now).await?;
        Ok(outcome)
    }

    async fn save(&self, outcome: &Outcome, now: &Zoned) -> Result<()> {
        let storage = self.object.storage();
        storage.put(STORAGE_KEY, to_store(outcome, now)?).await?;

        match outcome.next_wake {
            Some(wake) => {
                let delay = Duration::try_from(wake.duration_since(now.timestamp()));
                storage.set_alarm(delay.unwrap_or_default()).await?;
            }
            None => storage.delete_alarm().await?,
        }
        note_failure(self.write_usage(&outcome.usage).await);
        Ok(())
    }

    /// Only after the state is saved, or a repeated event would tell it again.
    async fn write_usage(&self, events: &[UsageEvent]) -> Result<()> {
        if events.is_empty() {
            return Ok(());
        }
        let id = usage::id(&self.object.storage()).await?;
        usage::write(&self.env, &id, events)
    }
}

/// A usage event that can't be written must never fail a request or an alarm. The log says
/// neither which one it was nor whose.
fn note_failure(written: Result<()>) {
    if let Err(error) = written {
        console_error!("Usage not measured: {error}");
    }
}

fn to_store(outcome: &Outcome, now: &Zoned) -> Result<String> {
    let stored = Stored {
        time_zone: now.time_zone().iana_name().unwrap_or(UTC).to_owned(),
        state: outcome.state.clone(),
    };
    Ok(serde_json::to_string(&stored)?)
}
