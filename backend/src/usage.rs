//! Writes down for the Host that something happened (`docs/measuring.md`). What, the rules decide.

use crate::random_text;
use mavie_rules::UsageEvent;
use worker::{AnalyticsEngineDataPointBuilder, Env, Result, Storage};

const DATASET: &str = "USAGE";
/// Names the owner in the events and is good for nothing else. Only their object has it, so once
/// that is erased, nobody can tell any more whose events those were.
const ID: &str = "usage_id";

/// Made when it is first needed.
pub async fn id(storage: &Storage) -> Result<String> {
    if let Some(id) = storage.get(ID).await? {
        return Ok(id);
    }
    let id = random_text()?;
    storage.put(ID, &id).await?;
    Ok(id)
}

/// Cloudflare adds the time.
pub fn write(env: &Env, id: &str, events: &[UsageEvent]) -> Result<()> {
    let dataset = env.analytics_engine(DATASET)?;
    for event in events {
        AnalyticsEngineDataPointBuilder::new()
            .indexes([id])
            .add_blob(event.name())
            .write_to(&dataset)?;
    }
    Ok(())
}
