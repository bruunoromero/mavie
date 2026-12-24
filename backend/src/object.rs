//! The single Durable Object that holds all state and the alarm (ADR-0002).

use crate::push::{NotSent, public_key, save_subscription, send};
use jiff::{Timestamp, Zoned, tz::TimeZone};
use mavie_rules::{Action, Event, Outcome, Receipt, State, handle, screen};
use serde::{Deserialize, Serialize};
use std::time::Duration;
use worker::{
    Date, DurableObject, Env, Error, Method, Request, Response, Result, console_error,
    durable_object, wasm_bindgen,
};

/// Carries the phone's time zone as an IANA name, on every request.
const TIME_ZONE_HEADER: &str = "Time-Zone";
const STORAGE_KEY: &str = "mavie";

/// What is stored, as JSON. It must stay readable by later versions, like [`State`].
#[derive(Default, Serialize, Deserialize)]
struct Stored {
    /// The time zone the phone last acted from, for when the alarm fires without it.
    time_zone: String,
    state: State,
}

#[durable_object]
pub struct Mavie {
    object: worker::State,
}

impl DurableObject for Mavie {
    fn new(object: worker::State, _env: Env) -> Self {
        Self { object }
    }

    async fn fetch(&self, mut req: Request) -> Result<Response> {
        let Some(now) = req
            .headers()
            .get(TIME_ZONE_HEADER)?
            .and_then(|time_zone| now_in(&time_zone).ok())
        else {
            return Response::error("Missing or unknown time zone", 400);
        };

        let state = match (req.method(), req.path().as_str()) {
            (Method::Get, "/api/screen") => self.load().await?.state,
            (Method::Post, "/api/actions") => {
                let Ok(action) = req.json::<Action>().await else {
                    return Response::error("Unknown action", 400);
                };
                let state = self.load().await?.state;
                let applied = self.apply(state, &now, Event::Owner(action)).await?;
                if !applied.all_sent {
                    return Response::error("Saved, but a push could not be sent", 502);
                }
                applied.state
            }
            // From `report` in frontend/service-worker.js, once for each push that arrived.
            (Method::Post, "/api/push/receipt") => {
                let Ok(receipt) = req.json::<Receipt>().await else {
                    return Response::error("Unreadable receipt", 400);
                };
                let state = self.load().await?.state;
                self.record(state, &now, Event::TestPushReceived(receipt))
                    .await?;
                return Response::empty();
            }
            // Not a `GET`, because the first request makes the key.
            (Method::Post, "/api/push/key") => {
                return Response::ok(public_key(&self.object.storage()).await?);
            }
            (Method::Post, "/api/push/subscription") => {
                let app = req.url()?.origin().ascii_serialization();
                let saved = match req.json().await {
                    Ok(subscription) => {
                        save_subscription(&self.object.storage(), subscription, app).await?
                    }
                    Err(_) => None,
                };
                let Some(subscription) = saved else {
                    return Response::error("Unusable subscription", 400);
                };
                let state = self.load().await?.state;
                self.record(state, &now, Event::PhoneSaved(subscription))
                    .await?;
                return Response::empty();
            }
            _ => return Response::error("Not found", 404),
        };
        Response::from_json(&screen(&state, &now))
    }

    async fn alarm(&self) -> Result<Response> {
        let Stored { time_zone, state } = self.load().await?;
        // A push that fails is only logged: an error would repeat the alarm, and by then
        // the push is no longer due.
        self.apply(state, &now_in(&time_zone)?, Event::AlarmFired)
            .await?;
        Response::empty()
    }
}

impl Mavie {
    async fn load(&self) -> Result<Stored> {
        let stored: Option<String> = self.object.storage().get(STORAGE_KEY).await?;
        match stored {
            Some(json) => Ok(serde_json::from_str(&json)?),
            None => Ok(Stored::default()),
        }
    }

    /// Runs one event through the rules and carries out what they decide. The state is
    /// saved before anything is sent, so that a repeated event can't send it again.
    async fn apply(&self, state: State, now: &Zoned, event: Event) -> Result<Applied> {
        let outcome = self.record(state, now, event).await?;

        let mut all_sent = true;
        for push in outcome.pushes {
            let news = match send(&self.object.storage(), &push).await {
                Ok(()) => push.test_push.map(Event::TestPushSent),
                Err(reason) => {
                    console_error!("Push not sent: {reason}");
                    all_sent = false;
                    match reason {
                        NotSent::Gone(subscription) => Some(Event::PhoneGone(subscription)),
                        NotSent::NoPhone | NotSent::Failed(_) => None,
                    }
                }
            };
            if let Some(news) = news {
                // Other requests may have changed the state while this waited.
                let Stored { time_zone, state } = self.load().await?;
                self.record(state, &now_in(&time_zone)?, news).await?;
            }
        }
        Ok(Applied {
            state: outcome.state,
            all_sent,
        })
    }

    /// Runs one event through the rules, saves the state and sets the alarm. Sending the
    /// pushes is left to the caller.
    async fn record(&self, state: State, now: &Zoned, event: Event) -> Result<Outcome> {
        let outcome = handle(state, now, event);
        let storage = self.object.storage();

        let stored = Stored {
            time_zone: now.time_zone().iana_name().unwrap_or("UTC").to_owned(),
            state: outcome.state.clone(),
        };
        storage
            .put(STORAGE_KEY, serde_json::to_string(&stored)?)
            .await?;

        match outcome.next_wake {
            Some(wake) => {
                let delay = Duration::try_from(wake.duration_since(now.timestamp()));
                storage.set_alarm(delay.unwrap_or_default()).await?;
            }
            None => storage.delete_alarm().await?,
        }
        Ok(outcome)
    }
}

/// What came of an event.
struct Applied {
    state: State,
    /// Whether the push service took every push.
    all_sent: bool,
}

fn now_in(time_zone: &str) -> Result<Zoned> {
    let error = |error: jiff::Error| Error::RustError(error.to_string());
    let now = Timestamp::from_millisecond(Date::now().as_millis() as i64).map_err(error)?;
    Ok(now.to_zoned(TimeZone::get(time_zone).map_err(error)?))
}
