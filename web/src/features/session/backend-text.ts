import type { Translate } from "./composer/usage-format"

/**
 * The English the backend writes for people (approval reasons, denials, auto
 * mode's rules), read in the interface's language. The backend keeps writing
 * English because the model and the TUI read the same text; anything not
 * listed here is shown as written.
 */

const RULES = new Map<string, string>([
  ["It reads configuration or credential files in the home directory", "backend.rule.secrets"],
  ["It deletes files outside the workspace, or the workspace itself", "backend.rule.deletion"],
  ["It force-pushes or deletes a remote branch", "backend.rule.forcePush"],
  ["It runs a command as another user", "backend.rule.otherUser"],
  ["It changes system or user configuration", "backend.rule.configuration"],
  ["It runs code downloaded from the network", "backend.rule.downloaded"],
  ["Its command is nested too deeply to check", "backend.rule.unreadable"],
  ["It only reads files in the workspace", "backend.rule.readOnly"],
  ["Auto mode could not check this call", "backend.autoUnchecked"],
  ["Tool execution denied by user", "backend.deniedByUser"],
  ["Tool execution rejected by the team leader", "backend.leaderRejected"],
  ["Tool execution not approved: the team leader did not decide", "backend.leaderUndecided"],
  ["Tool execution not approved: no team leader can decide it", "backend.noLeader"],
  ["No one is available to answer questions in this session. Proceed without asking.", "backend.noOneToAsk"],
  ["The question was cancelled before the user answered.", "backend.questionCancelled"],
  ["User declined to answer. Proceed without these answers.", "backend.questionDeclined"],
  ["A file write without a verified workspace target requires approval", "backend.writeUnverified"],
  ["No image adapter in this build", "backend.modality.noAdapter"],
  ["The image adapter is unavailable", "backend.modality.adapterUnavailable"],
  ["No selectable model is served by an available adapter", "backend.modality.noServedModel"],
  ["No selectable vision model", "backend.modality.noVisionModel"],
  ["Model is no longer selectable", "backend.modality.notSelectable"],
  ["Model is not a selectable vision model", "backend.modality.notVision"],
  ["No available adapter serves the configured model", "backend.modality.noAdapterServes"],
])

const RISKS = new Map<string, string>([
  ["reading files", "backend.risk.read"],
  ["writing files", "backend.risk.write"],
  ["starting processes", "backend.risk.execute"],
  ["network access", "backend.risk.network"],
  ["session operations", "backend.risk.session"],
  ["unclassified tools", "backend.risk.unclassified"],
])

const PRESETS = new Set(["ask", "workspace-write", "auto", "full-access", "plan", "read-only"])

/** The generic ask of a preset: the approval card already says what it asks for. */
const PRESET_ASKS = /^Tool `[^`]+` requires approval for .+ under the [\w-]+ preset$/u

function mode(t: Translate, preset: string): string {
  return PRESETS.has(preset) ? t(`composer.mode.${preset}`) : preset
}

function risk(t: Translate, what: string): string {
  const key = RISKS.get(what)
  return key === undefined ? what : t(key)
}

/** The backend's sentences with a part that varies, each read with its parts; the first match wins. */
const FORMS: Array<[RegExp, (t: Translate, parts: string[]) => string]> = [
  [/^Auto mode: ([\s\S]+)$/u, (t, [reason = ""]) => t("backend.autoMode", { reason: localizeBackendText(t, reason) })],
  [/^Auto review: ([\s\S]+)$/u, (t, [reason = ""]) => t("backend.autoReview", { reason: localizeBackendText(t, reason) })],
  // The line after the reason tells the model what to do next; the operator reads the block alone.
  [/^Auto mode blocked this call\. Reason: ([\s\S]+)\nFind another way within the user's request, or stop and tell the user what you need\.$/u, (t, [reason = ""]) => t("backend.autoBlocked", { reason: localizeBackendText(t, reason) })],
  [/^Tool execution not approved: the team leader's approval failed: ([\s\S]+)$/u, (t, [reason = ""]) => t("backend.leaderApprovalFailed", { reason: localizeBackendText(t, reason) })],
  [/^Writing outside the session workspace requires approval: ([\s\S]+)$/u, (t, [path = ""]) => t("backend.writeOutside", { path })],
  [/^Reading outside the session workspace requires approval, which a read of several paths cannot ask for: ([\s\S]+)\. Read that file with its own read call\.$/u, (t, [path = ""]) => t("backend.readOutsideBatch", { path })],
  [/^Reading outside the session workspace requires approval: ([\s\S]+)$/u, (t, [path = ""]) => t("backend.readOutside", { path })],
  [/^Tool `([^`]+)` is not allowed by the ([\w-]+) preset \((.+)\)$/u, (t, [, preset = "", what = ""]) => t("backend.presetDenies", { mode: mode(t, preset), what: risk(t, what) })],
  [/^Tool `([^`]+)` is disallowed by the permission policy$/u, (t, [tool = ""]) => t("backend.policyDenies", { tool })],
  [/^Writing to a system path is not allowed by the ([\w-]+) preset$/u, (t, [preset = ""]) => t("backend.systemPath", { mode: mode(t, preset) })],
  [/^Writing to a session-owned file is not allowed by the ([\w-]+) preset$/u, (t, [preset = ""]) => t("backend.sessionOwned", { mode: mode(t, preset) })],
]

/** `text` in the interface's language when the backend wrote it from a known form, else as written: also when a text it needs has no translation. */
export function localizeBackendText(t: Translate, text: string): string {
  let missing = false
  const known: Translate = (...args) => {
    const value = t(...args)
    if (value === args[0]) missing = true
    return value
  }
  const localized = localize(known, text)
  return missing ? text : localized
}

function localize(t: Translate, text: string): string {
  const trimmed = text.trim()
  const rule = RULES.get(trimmed)
  if (rule !== undefined) return t(rule)
  for (const [form, read] of FORMS) {
    const match = form.exec(trimmed)
    if (match !== null) return read(t, match.slice(1).map((part) => part ?? ""))
  }
  return text
}

/** An approval card's reason to show under its title, or none when it only names the mode that asks. */
export function approvalReason(t: Translate, reason: string | undefined): string | undefined {
  if (reason === undefined || reason.trim() === "" || PRESET_ASKS.test(reason.trim())) return undefined
  return localizeBackendText(t, reason)
}
