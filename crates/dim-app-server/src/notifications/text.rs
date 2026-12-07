//! What a notification says: a short text in the user's language, with
//! Session text masked and cut short.
use regex::Regex;
use serde::Deserialize;
use std::sync::LazyLock;

const TITLE_CHARS: usize = 80;
const DETAIL_CHARS: usize = 300;
const MASK: &str = "******";

/// The language of the texts; the web workspace saves its own.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
pub(crate) enum Language {
    #[default]
    #[serde(rename = "en")]
    En,
    #[serde(rename = "zh")]
    Zh,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum NoticeKind {
    TurnCompleted,
    TurnFailed,
    ApprovalPending {
        tool: String,
    },
    QuestionPending,
    PlanPending,
    /// A scheduled run's terminal state, as Scheduler names it.
    ScheduleEnded {
        state: String,
    },
}

#[derive(Clone, Debug)]
pub(crate) struct Notice {
    pub(crate) kind: NoticeKind,
    /// The Session's title, or the scheduled job's name.
    pub(crate) title: Option<String>,
    pub(crate) duration_ms: Option<u64>,
    /// Session text (the reply, the error, the request or the question),
    /// masked and shortened when the text is written.
    pub(crate) detail: Option<String>,
}

impl Notice {
    pub(crate) fn text(&self, language: Language) -> String {
        let zh = language == Language::Zh;
        let pick = |en: &'static str, cn: &'static str| if zh { cn } else { en };
        let headline = match &self.kind {
            NoticeKind::TurnCompleted => pick("✅ Task completed", "✅ 任务完成"),
            NoticeKind::TurnFailed => pick("❌ Task failed", "❌ 任务失败"),
            NoticeKind::ApprovalPending { .. } => pick("⏸ Approval needed", "⏸ 等待审批"),
            NoticeKind::QuestionPending => pick("💬 Waiting for your answer", "💬 等待回答"),
            NoticeKind::PlanPending => pick("📋 Plan ready for review", "📋 计划待确认"),
            NoticeKind::ScheduleEnded { state } => match state.as_str() {
                "completed" => pick("✅ Scheduled job completed", "✅ 定时任务完成"),
                "timed_out" => pick("⏱ Scheduled job timed out", "⏱ 定时任务超时"),
                "cancelled" => pick("⏹ Scheduled job cancelled", "⏹ 定时任务已取消"),
                _ => pick("❌ Scheduled job failed", "❌ 定时任务失败"),
            },
        };
        let title = self
            .title
            .as_deref()
            .map(|title| shorten(&collapse(&mask(title)), TITLE_CHARS))
            .filter(|title| !title.is_empty())
            .unwrap_or_else(|| pick("Untitled session", "未命名会话").to_owned());
        let mut lines = vec![format!("{headline}{}{title}", pick(": ", "："))];
        if let Some(duration) = self.duration_ms {
            lines.push(took(duration, zh));
        }
        if let NoticeKind::ApprovalPending { tool } = &self.kind {
            lines.push(format!("{}{tool}", pick("Tool: ", "工具：")));
        }
        if let Some(detail) = self
            .detail
            .as_deref()
            .map(|detail| shorten(&mask(detail), DETAIL_CHARS))
            .filter(|detail| !detail.is_empty())
        {
            lines.push(String::new());
            lines.push(detail);
        }
        lines.join("\n")
    }
}

pub(crate) fn test_text(language: Language) -> &'static str {
    match language {
        Language::En => "🔔 Test message: notifications are connected.",
        Language::Zh => "🔔 测试消息：通知已接通。",
    }
}

fn took(ms: u64, zh: bool) -> String {
    let seconds = ms.div_ceil(1000);
    let (hours, minutes, seconds) = (seconds / 3600, seconds / 60 % 60, seconds % 60);
    match (zh, hours, minutes) {
        (true, 0, 0) => format!("用时 {seconds} 秒"),
        (true, 0, _) => format!("用时 {minutes} 分 {seconds} 秒"),
        (true, _, _) => format!("用时 {hours} 小时 {minutes} 分"),
        (false, 0, 0) => format!("Took {seconds}s"),
        (false, 0, _) => format!("Took {minutes}m {seconds}s"),
        (false, _, _) => format!("Took {hours}h {minutes}m"),
    }
}

fn collapse(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn shorten(text: &str, limit: usize) -> String {
    let mut lines = Vec::new();
    for line in text.trim().lines().map(str::trim_end) {
        if !(line.is_empty() && lines.last().is_some_and(|last: &&str| last.is_empty())) {
            lines.push(line);
        }
    }
    let text = lines.join("\n");
    if text.chars().count() <= limit {
        return text;
    }
    let mut cut: String = text.chars().take(limit.saturating_sub(1)).collect();
    cut.truncate(cut.trim_end().len());
    cut.push('…');
    cut
}

static SECRETS: LazyLock<Vec<(Regex, &'static str)>> = LazyLock::new(|| {
    [
        (
            r"(?s)-----BEGIN [A-Z0-9 ]*PRIVATE KEY-----.*?(?:-----END [A-Z0-9 ]*PRIVATE KEY-----|\z)",
            MASK,
        ),
        (
            r"\b(?:sk-(?:ant-|proj-)?[A-Za-z0-9_-]{16,}|gh[pousr]_[A-Za-z0-9]{20,}|github_pat_[A-Za-z0-9_]{20,}|glpat-[A-Za-z0-9_-]{20,}|xox[abprs]-[A-Za-z0-9-]{10,}|AKIA[0-9A-Z]{16}|AIza[0-9A-Za-z_-]{35})",
            MASK,
        ),
        (
            r"\beyJ[A-Za-z0-9_-]{8,}\.[A-Za-z0-9_-]{8,}\.[A-Za-z0-9_-]{8,}",
            MASK,
        ),
        (r"(?i)\b(bearer\s+)[A-Za-z0-9._~+/-]{12,}=*", "${1}******"),
        (
            r"(?i)\b([a-z][a-z0-9+.-]*://)[^\s/:@]+:[^\s/@]+@",
            "${1}******@",
        ),
        (
            r#"(?i)\b((?:api[_-]?key|access[_-]?key|secret[_-]?key|client[_-]?secret|access[_-]?token|refresh[_-]?token|auth[_-]?token|private[_-]?key|password|passwd|secret|token)["']?\s*[:=]\s*["']?)[^\s"'&,;]{4,}"#,
            "${1}******",
        ),
    ]
    .into_iter()
    .map(|(pattern, replacement)| {
        (
            Regex::new(pattern).expect("valid secret pattern"),
            replacement,
        )
    })
    .collect()
});

/// `text` with credentials that commonly leak into replies and commands
/// (keys, tokens, passwords, private keys) replaced by `******`.
pub(crate) fn mask(text: &str) -> String {
    SECRETS
        .iter()
        .fold(text.to_owned(), |text, (pattern, replacement)| {
            pattern.replace_all(&text, *replacement).into_owned()
        })
}
