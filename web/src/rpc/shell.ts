/** Shell mode (`!command`, `!!command`): `shell.run` replies and progress, and the run a `!` command records (ShellInput §3, A.3). */
import { bool, fail, obj, optStr, str } from "./read-core"

export type ShellMode = "record" | "private"
export type ShellStatus = "completed" | "stopped" | "failed"

/** How a run ended; `exit` is the exit code, or the signal that ended it. */
export type ShellOutcome = { status: ShellStatus; exit?: string; reason?: string; truncated: boolean }

/** A finished run as `shell.run` replies; `recordError` says a `!` run's output could not be recorded. */
export type ShellResult = ShellOutcome & { output: string; recordError?: string }

/** A run the timeline shows: recorded by a `!` command, read back from its input. */
export type ShellRecord = ShellOutcome & { command: string; output: string }

function status(value: string, at: string): ShellStatus {
  return value === "completed" || value === "stopped" || value === "failed" ? value : fail(at, "a shell run status")
}

export function readShellResult(value: unknown): ShellResult {
  const source = obj(value, "shell.run")
  const exitCode = source.exitCode
  if (exitCode !== undefined && exitCode !== null && !Number.isSafeInteger(exitCode)) fail("shell.run.exitCode", "an integer")
  const exit = typeof exitCode === "number" ? String(exitCode) : optStr(source, "signal", "shell.run")
  const reason = optStr(source, "reason", "shell.run")
  const recorded = source.recorded === undefined || source.recorded === null ? undefined : obj(source.recorded, "shell.run.recorded")
  const recordError = recorded?.error === undefined ? undefined : str(obj(recorded.error, "shell.run.recorded.error"), "message", "shell.run.recorded.error")
  return {
    status: status(str(source, "status", "shell.run"), "shell.run.status"),
    output: str(source, "output", "shell.run"),
    truncated: bool(source, "truncated", "shell.run"),
    ...(exit === undefined ? {} : { exit }),
    ...(reason === undefined ? {} : { reason }),
    ...(recordError === undefined ? {} : { recordError }),
  }
}

/** One `management.progress` item of a run: output text, after `skipped` bytes that were left out. */
export function readShellProgress(value: unknown): { text: string; skipped: number } {
  const source = obj(value, "shell.run progress")
  const skipped = source.skipped
  return { text: str(source, "text", "shell.run progress"), skipped: typeof skipped === "number" && skipped > 0 ? skipped : 0 }
}

const OPEN = "<lacus-shell-input "
const CLOSE = "</lacus-shell-input>"

function unescape(text: string): string {
  return text.replaceAll("&lt;", "<").replaceAll("&gt;", ">").replaceAll("&quot;", "\"").replaceAll("&amp;", "&")
}

/** The run in a `<lacus-shell-input kind="command">` input; anything else is not one. A multi-line command reads as its first line. */
export function parseShellRecord(text: string): ShellRecord | undefined {
  if (!text.startsWith(OPEN) || !text.endsWith(CLOSE)) return undefined
  const rest = text.slice(OPEN.length, -CLOSE.length)
  const split = rest.indexOf(">\n")
  if (split < 0) return undefined
  const attributes = rest.slice(0, split)
  const attribute = (name: string): string | undefined => {
    const match = new RegExp(`(?:^|\\s)${name}="([^"]*)"`).exec(attributes)
    return match === null ? undefined : unescape(match[1]!)
  }
  const kind = attribute("kind")
  const outcome = attribute("status")
  if (kind !== "command" || (outcome !== "completed" && outcome !== "stopped" && outcome !== "failed")) return undefined
  const body = unescape(rest.slice(split + 2)).replace(/\n$/, "")
  const newline = body.indexOf("\n")
  const first = newline < 0 ? body : body.slice(0, newline)
  if (!first.startsWith("$ ")) return undefined
  const exit = attribute("exit")
  return {
    command: first.slice(2),
    output: newline < 0 ? "" : body.slice(newline + 1),
    status: outcome,
    truncated: attribute("truncated") === "true",
    ...(exit === undefined || exit === "" ? {} : { exit }),
  }
}
