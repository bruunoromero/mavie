//! The single Durable Object that holds all state and the alarm (ADR-0002).

#[cfg(debug_assertions)]
use crate::debug;
use crate::push::{NotSent, public_key, save_subscription, send};
use jiff::{Timestamp, Zoned, tz::TimeZone};
use mavie_rules::{Action, Event, Outcome, Receipt, State, handle, screen};
use serde::{Deserialize, Serialize};
use std::time::Duration;
use worker::{
    Date, DurableObject, Env, Error, Method, Request, Response, Result, console_error, console_log,
    durable_object, wasm_bindgen,
};

/// Carries the phone's time zone as an IANA name, on every request.
const TIME_ZONE_HEADER: &str = "Time-Zone";
const STORAGE_KEY: &str = "mavie";

/// What is stored, as JSON. It must stay readable, like [`State`].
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
        let time_zone = req.headers().get(TIME_ZONE_HEADER)?.unwrap_or_default();
        let Ok(now) = self.now_in(&time_zone).await else {
            return Response::error("Missing or unknown time zone", 400);
        };

        let state = match (req.method(), req.path().as_str()) {
            (Method::Get, "/api/screen") => self.load().await?.state,
            // The same screen, for an owner who just opened the app.
            (Method::Post, "/api/screen") => self.opened(&now).await?,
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
            #[cfg(debug_assertions)]
            (Method::Get, debug::STATE_PATH) => {
                return Response::from_json(&self.load().await?.state);
            }
            #[cfg(debug_assertions)]
            (Method::Post, debug::SETUP_PATH) => {
                let Ok(setup) = req.json::<debug::Setup>().await else {
                    return Response::error(debug::UNREADABLE, 400);
                };
                if let Some(now) = setup.now {
                    debug::set_clock(&self.object.storage(), now).await?;
                }
                let state = match setup.state {
                    Some(state) => state,
                    None => self.load().await?.state,
                };
                // As if the time had passed: what is due by now happens.
                let now = self.now_in(&time_zone).await?;
                let applied = self.apply(state, &now, Event::AlarmFired).await?;
                return Response::from_json(&screen(&applied.state, &now));
            }
            _ => return Response::error("Not found", 404),
        };
        Response::from_json(&screen(&state, &now))
    }

    async fn alarm(&self) -> Result<Response> {
        let Stored { time_zone, state } = self.load().await?;
        // A push that fails is only logged: an error would repeat the alarm, and by then
        // the push is no longer due.
        self.apply(state, &self.now_in(&time_zone).await?, Event::AlarmFired)
            .await?;
        Response::empty()
    }
}

impl Mavie {
    async fn now_in(&self, time_zone: &str) -> Result<Zoned> {
        let error = |error: jiff::Error| Error::RustError(error.to_string());
        let now = Date::now().as_millis() as i64;
        #[cfg(debug_assertions)]
        let now = now + debug::clock_ahead_ms(&self.object.storage()).await?;
        let now = Timestamp::from_millisecond(now).map_err(error)?;
        Ok(now.to_zoned(TimeZone::get(time_zone).map_err(error)?))
    }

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
                    match &reason {
                        // Nothing is wrong, and most browser checks are such an owner.
                        NotSent::NoPhone => console_log!("Push not sent: {reason}"),
                        _ => console_error!("Push not sent: {reason}"),
                    }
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
                self.record(state, &self.now_in(&time_zone).await?, news)
                    .await?;
            }
        }
        Ok(Applied {
            state: outcome.state,
            all_sent,
        })
    }

    /// Opening the app happens often and mostly changes nothing. Then nothing is written, and
    /// the alarm is still the right one, because it follows from the state. An opening never
    /// brings pushes, so there are none to send.
    async fn opened(&self, now: &Zoned) -> Result<State> {
        let before = self.load().await?;
        let json = serde_json::to_string(&before)?;
        let outcome = handle(before.state, now, Event::AppOpened);
        if to_store(&outcome, now)? != json {
            self.save(&outcome, now).await?;
        }
        Ok(outcome.state)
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
        Ok(())
    }
}

fn to_store(outcome: &Outcome, now: &Zoned) -> Result<String> {
    let stored = Stored {
        time_zone: now.time_zone().iana_name().unwrap_or("UTC").to_owned(),
        state: outcome.state.clone(),
    };
    Ok(serde_json::to_string(&stored)?)
}

/// What came of an event.
struct Applied {
    state: State,
    /// Whether the push service took every push.
    all_sent: bool,
}
