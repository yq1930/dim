use super::{SessionStore, sqlite::error};
use crate::protocol::{SessionStats, UsageDay};
use dim_agent_runtime::Result;
use tokio_util::sync::CancellationToken;

/// Each model call counts once: a forked Session's copy of a `model/usage`
/// fact keeps the fact's id. A provider that reports no total counts its
/// prompt and completion tokens.
const DAYS: &str = "SELECT date(at / 1000, 'unixepoch', 'localtime') AS day, CAST(round(SUM(tokens)) AS INTEGER)
    FROM (SELECT MIN(json_extract(body, '$.record.event.create_at')) AS at,
                 MAX(CASE WHEN json_extract(body, '$.record.event.data.usage.totalTokens') > 0
                          THEN json_extract(body, '$.record.event.data.usage.totalTokens')
                          ELSE json_extract(body, '$.record.event.data.usage.promptTokens')
                             + json_extract(body, '$.record.event.data.usage.completionTokens') END) AS tokens
          FROM timeline_events WHERE kind = 'model/usage' GROUP BY event_id)
    WHERE at IS NOT NULL AND tokens > 0
    GROUP BY day ORDER BY day";

/// A turn's time runs from its start to its completed end; a cancelled or
/// failed turn has none.
const LONGEST_TURN: &str = "SELECT MAX(finish - start)
    FROM (SELECT MIN(CASE WHEN kind = 'turn/start' THEN json_extract(body, '$.record.event.create_at') END) AS start,
                 MAX(CASE WHEN kind = 'turn/end' AND json_extract(body, '$.record.event.data.status') = 'completed'
                          THEN json_extract(body, '$.record.event.create_at') END) AS finish
          FROM timeline_events WHERE kind IN ('turn/start', 'turn/end')
          GROUP BY json_extract(body, '$.record.event.data.turn_id'))
    WHERE finish > start";

impl SessionStore {
    pub(crate) async fn stats(&self, cancel: CancellationToken) -> Result<SessionStats> {
        self.timeline
            .db
            .run_read_cancellable(cancel, |connection| {
                let today = connection
                    .query_row("SELECT date('now', 'localtime')", [], |row| row.get(0))
                    .map_err(error)?;
                let days = connection
                    .prepare(DAYS)
                    .map_err(error)?
                    .query_map([], |row| {
                        Ok(UsageDay {
                            date: row.get(0)?,
                            tokens: row.get::<_, i64>(1)?.max(0) as u64,
                        })
                    })
                    .map_err(error)?
                    .collect::<rusqlite::Result<_>>()
                    .map_err(error)?;
                let longest_turn_ms = connection
                    .query_row(LONGEST_TURN, [], |row| row.get::<_, Option<i64>>(0))
                    .map_err(error)?
                    .map(|ms| ms as u64);
                Ok(SessionStats {
                    today,
                    days,
                    longest_turn_ms,
                })
            })
            .await
    }
}
