use super::{SessionStore, sqlite::error};
use crate::protocol::{RequestUsage, SessionStats, UsageDay};
use lacus_agent_runtime::{AgentError, Result};
use lacus_agent_types::Usage;
use std::collections::{BTreeMap, HashMap, HashSet};
use tokio_util::sync::CancellationToken;

/// The facts of every model request with the local date and hour each was
/// written in: the call names the provider and model, each `model/usage`
/// fact counts tokens and the output end carries the outcome.
const REQUEST_FACTS: &str = "SELECT kind, event_id,
        json_extract(body, '$.record.event.data.request_id'),
        json_extract(body, '$.record.event.create_at'),
        date(json_extract(body, '$.record.event.create_at') / 1000, 'unixepoch', 'localtime'),
        CAST(strftime('%H', json_extract(body, '$.record.event.create_at') / 1000, 'unixepoch', 'localtime') AS INTEGER),
        CASE kind WHEN 'model/call' THEN json_extract(body, '$.record.event.data.request.providerId')
                  WHEN 'model/usage' THEN json_extract(body, '$.record.event.data.usage')
                  ELSE json_extract(body, '$.record.event.data.status') END,
        CASE kind WHEN 'model/call' THEN json_extract(body, '$.record.event.data.request.modelId') END
    FROM timeline_events WHERE kind IN ('model/call', 'model/usage', 'step/model-output-end')";

/// A turn's time runs from its start to its completed end; a cancelled or
/// failed turn has none.
const LONGEST_TURN: &str = "SELECT MAX(finish - start)
    FROM (SELECT MIN(CASE WHEN kind = 'turn/start' THEN json_extract(body, '$.record.event.create_at') END) AS start,
                 MAX(CASE WHEN kind = 'turn/end' AND json_extract(body, '$.record.event.data.status') = 'completed'
                          THEN json_extract(body, '$.record.event.create_at') END) AS finish
          FROM timeline_events WHERE kind IN ('turn/start', 'turn/end')
          GROUP BY json_extract(body, '$.record.event.data.turn_id'))
    WHERE finish > start";

struct Fact {
    kind: String,
    event_id: Option<String>,
    request_id: Option<String>,
    at: Option<i64>,
    date: Option<String>,
    hour: Option<u8>,
    value: Option<String>,
    model_id: Option<String>,
}

/// When a fact was written: Unix milliseconds, local date and local hour.
#[derive(Clone)]
struct Written {
    at: i64,
    date: String,
    hour: u8,
}

struct Call {
    written: Written,
    provider_id: String,
    model_id: String,
}

#[derive(Default)]
struct Request {
    call: Option<Call>,
    first_usage: Option<Written>,
    tokens: u64,
    prompt: u64,
    completion: u64,
    cache_read: u64,
    cache_write: u64,
    cache_prompt: u64,
    end: Option<(i64, String)>,
}

fn count(tokens: f64) -> u64 {
    tokens.max(0.).round() as u64
}

impl Request {
    /// A provider that reports no total counts its prompt and completion.
    fn add_usage(&mut self, usage: &Usage) {
        let prompt = count(usage.prompt_tokens);
        let completion = count(usage.completion_tokens);
        let total = count(usage.total_tokens);
        self.tokens += if total > 0 {
            total
        } else {
            prompt + completion
        };
        self.prompt += prompt;
        self.completion += completion;
        self.cache_write += usage.cache_write_tokens.map_or(0, count);
        if let Some(read) = usage.cache_read_tokens {
            self.cache_read += count(read);
            self.cache_prompt += prompt;
        }
    }

    /// When the request counts, its provider and its model: those of its
    /// call, or its first usage under no provider when the call is missing.
    fn key(&self) -> Option<(&Written, &str, &str)> {
        match &self.call {
            Some(call) => Some((&call.written, &call.provider_id, &call.model_id)),
            None => self.first_usage.as_ref().map(|written| (written, "", "")),
        }
    }

    fn add_to(&self, bucket: &mut RequestUsage) {
        let end = self.end.as_ref().map(|(at, status)| (*at, status.as_str()));
        bucket.requests += 1;
        match end {
            Some((_, "completed")) => bucket.completed += 1,
            Some((_, "failed")) => bucket.failed += 1,
            _ => {}
        }
        bucket.tokens += self.tokens;
        bucket.prompt_tokens += self.prompt;
        bucket.completion_tokens += self.completion;
        bucket.cache_read_tokens += self.cache_read;
        bucket.cache_write_tokens += self.cache_write;
        bucket.cache_prompt_tokens += self.cache_prompt;
        if let (Some(call), Some((end, "completed"))) = (&self.call, end)
            && self.completion > 0
            && end > call.written.at
        {
            bucket.output_tokens += self.completion;
            bucket.output_ms += (end - call.written.at) as u64;
        }
    }
}

/// Each model request once: a forked Session's copies of its facts keep the
/// request's id and the facts' ids.
fn model_requests(connection: &rusqlite::Connection) -> Result<HashMap<String, Request>> {
    let mut requests = HashMap::<String, Request>::new();
    let mut usages = HashSet::new();
    let mut query = connection.prepare(REQUEST_FACTS).map_err(error)?;
    let facts = query
        .query_map([], |row| {
            Ok(Fact {
                kind: row.get(0)?,
                event_id: row.get(1)?,
                request_id: row.get(2)?,
                at: row.get(3)?,
                date: row.get(4)?,
                hour: row.get(5)?,
                value: row.get(6)?,
                model_id: row.get(7)?,
            })
        })
        .map_err(error)?;
    for fact in facts {
        let fact = fact.map_err(error)?;
        let (Some(request_id), Some(at), Some(date), Some(hour), Some(value)) =
            (fact.request_id, fact.at, fact.date, fact.hour, fact.value)
        else {
            continue;
        };
        let written = Written { at, date, hour };
        match fact.kind.as_str() {
            "model/call" => {
                let request = requests.entry(request_id).or_default();
                if request
                    .call
                    .as_ref()
                    .is_none_or(|call| at < call.written.at)
                {
                    request.call = Some(Call {
                        written,
                        provider_id: value,
                        model_id: fact.model_id.unwrap_or_default(),
                    });
                }
            }
            "model/usage" => {
                if fact.event_id.is_some_and(|id| !usages.insert(id)) {
                    continue;
                }
                let usage: Usage = serde_json::from_str(&value)
                    .map_err(|e| AgentError::Storage(format!("Invalid model/usage fact: {e}")))?;
                let request = requests.entry(request_id).or_default();
                request.add_usage(&usage);
                if request
                    .first_usage
                    .as_ref()
                    .is_none_or(|first| at < first.at)
                {
                    request.first_usage = Some(written);
                }
            }
            _ => {
                let request = requests.entry(request_id).or_default();
                if request.end.as_ref().is_none_or(|(end, _)| at > *end) {
                    request.end = Some((at, value));
                }
            }
        }
    }
    Ok(requests)
}

fn bucket(written: &Written, hour: Option<u8>, provider_id: &str, model_id: &str) -> RequestUsage {
    RequestUsage {
        date: written.date.clone(),
        hour,
        provider_id: provider_id.to_owned(),
        model_id: model_id.to_owned(),
        ..Default::default()
    }
}

impl SessionStore {
    /// Model usage by the local day each request counts in; a request with
    /// neither a call nor usage is not one.
    pub(crate) async fn stats(&self, cancel: CancellationToken) -> Result<SessionStats> {
        self.timeline
            .db
            .run_read_cancellable(cancel, |connection| {
                let today: String = connection
                    .query_row("SELECT date('now', 'localtime')", [], |row| row.get(0))
                    .map_err(error)?;
                let requests = model_requests(connection)?;
                let mut days = BTreeMap::<&str, u64>::new();
                let mut daily = BTreeMap::<(&str, &str, &str), RequestUsage>::new();
                let mut hourly = BTreeMap::<(u8, &str, &str), RequestUsage>::new();
                for request in requests.values() {
                    let Some((written, provider_id, model_id)) = request.key() else {
                        continue;
                    };
                    let date = written.date.as_str();
                    *days.entry(date).or_default() += request.tokens;
                    request.add_to(
                        daily
                            .entry((date, provider_id, model_id))
                            .or_insert_with(|| bucket(written, None, provider_id, model_id)),
                    );
                    if date == today {
                        request.add_to(
                            hourly
                                .entry((written.hour, provider_id, model_id))
                                .or_insert_with(|| {
                                    bucket(written, Some(written.hour), provider_id, model_id)
                                }),
                        );
                    }
                }
                let longest_turn_ms = connection
                    .query_row(LONGEST_TURN, [], |row| row.get::<_, Option<i64>>(0))
                    .map_err(error)?
                    .map(|ms| ms as u64);
                Ok(SessionStats {
                    days: days
                        .into_iter()
                        .filter(|(_, tokens)| *tokens > 0)
                        .map(|(date, tokens)| UsageDay {
                            date: date.to_owned(),
                            tokens,
                        })
                        .collect(),
                    requests: daily.into_values().collect(),
                    hours: hourly.into_values().collect(),
                    today,
                    longest_turn_ms,
                    models: Vec::new(),
                })
            })
            .await
    }
}
