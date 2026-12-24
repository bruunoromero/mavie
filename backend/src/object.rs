//! The single Durable Object that holds all state and the alarm (ADR-0002).

use jiff::{Timestamp, Zoned, tz::TimeZone};
use mavie_rules::{Action, Event, Nudge, State, handle, screen};
use serde::{Deserialize, Serialize};
use std::time::Duration;
use worker::{
    Date, DurableObject, Env, Error, Method, Request, Response, Result, durable_object,
    wasm_bindgen,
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
                self.apply(state, &now, Event::Owner(action)).await?
            }
            _ => return Response::error("Not found", 404),
        };
        Response::from_json(&screen(&state, &now))
    }

    async fn alarm(&self) -> Result<Response> {
        let Stored { time_zone, state } = self.load().await?;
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

    /// Runs one event through the rules and carries out what they decide.
    async fn apply(&self, state: State, now: &Zoned, event: Event) -> Result<State> {
        let outcome = handle(state, now, event);
        let storage = self.object.storage();

        let stored = Stored {
            time_zone: now.time_zone().iana_name().unwrap_or("UTC").to_owned(),
            state: outcome.state,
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
        for nudge in outcome.nudges {
            send(nudge);
        }
        Ok(stored.state)
    }
}

/// No nudge exists yet; adding one won't compile until it is sent here.
fn send(nudge: Nudge) {
    match nudge {}
}

fn now_in(time_zone: &str) -> Result<Zoned> {
    let error = |error: jiff::Error| Error::RustError(error.to_string());
    let now = Timestamp::from_millisecond(Date::now().as_millis() as i64).map_err(error)?;
    Ok(now.to_zoned(TimeZone::get(time_zone).map_err(error)?))
}
