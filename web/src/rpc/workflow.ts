/**
 * Workflows: the `workflow.*` management methods of the Workflow package
 * (docs/design/plugins/Workflow.md, A.3–A.4) and the `runtime.*` methods of
 * RuntimeManager (docs/design/plugins/RuntimeManager.md §5) its Node runtime
 * comes from, read at this boundary.
 */
import { fail, obj, arr, str, optStr, num, bool, type Json } from "./read-core"

export type RuntimeStatus = "off" | "acquiring" | "failed" | "starting" | "ready" | "down"

/** What an acquisition is doing; `received` and `total` count the archive's bytes while it downloads. */
export type RuntimeProgress = { step: "checksum" | "download" | "unpack" | "packages"; received?: number; total?: number }

export type RuntimeEntry = {
  name: string
  source: "download" | "system"
  version?: string
  status: RuntimeStatus
  reason?: string
  progress?: RuntimeProgress
}

export type WorkflowSource = "user" | "project" | "plugin"

export type WorkflowParameter = { name: string; required?: boolean; description?: string; default?: string }

export type WorkflowDefinition = {
  name: string
  source: WorkflowSource
  enabled: boolean
  description?: string
  parameters: WorkflowParameter[]
  valid: boolean
  issues: string[]
}

export type WorkflowListing = { definitions: WorkflowDefinition[]; truncated: boolean }

export type WorkflowRunState = "running" | "stopping" | "completed" | "failed" | "stopped" | "interrupted"
export type WorkflowStageState = "waiting" | "launching" | "running" | "completed" | "failed" | "stopped" | "skipped" | "lost"

export type WorkflowStage = { id: string; state: WorkflowStageState; sessionId?: string; result?: string; reason?: string }

export type WorkflowRun = {
  runId: string
  name: string
  source: WorkflowSource
  cwd: string
  params: Record<string, string>
  createdAt: string
  endedAt?: string
  state: WorkflowRunState
  stages: WorkflowStage[]
  log: { at: string; message: string }[]
}

const STATUSES: readonly RuntimeStatus[] = ["off", "acquiring", "failed", "starting", "ready", "down"]
const STEPS: readonly RuntimeProgress["step"][] = ["checksum", "download", "unpack", "packages"]
const SOURCES: readonly WorkflowSource[] = ["user", "project", "plugin"]
const RUN_STATES: readonly WorkflowRunState[] = ["running", "stopping", "completed", "failed", "stopped", "interrupted"]
const STAGE_STATES: readonly WorkflowStageState[] = ["waiting", "launching", "running", "completed", "failed", "stopped", "skipped", "lost"]

function choice<T extends string>(value: unknown, choices: readonly T[], at: string): T {
  return choices.find((entry) => entry === value) ?? fail(at, choices.join(", "))
}

function optional<T>(source: Json, key: string, read: (source: Json, key: string, at: string) => T, at: string): T | undefined {
  return source[key] === undefined || source[key] === null ? undefined : read(source, key, at)
}

function readRuntime(value: unknown, at: string): RuntimeEntry {
  const source = obj(value, at)
  const version = optStr(source, "version", at)
  const reason = optStr(source, "reason", at)
  const progress = source.progress === undefined || source.progress === null ? undefined : (() => {
    const entry = obj(source.progress, `${at}.progress`)
    const received = optional(entry, "received", num, `${at}.progress`)
    const total = optional(entry, "total", num, `${at}.progress`)
    return { step: choice(entry.step, STEPS, `${at}.progress.step`), ...(received === undefined ? {} : { received }), ...(total === undefined ? {} : { total }) }
  })()
  return {
    name: str(source, "name", at),
    source: choice(source.source, ["download", "system"] as const, `${at}.source`),
    ...(version === undefined ? {} : { version }),
    status: choice(source.status, STATUSES, `${at}.status`),
    ...(reason === undefined ? {} : { reason }),
    ...(progress === undefined ? {} : { progress }),
  }
}

/** `runtime.list`: every plugin runtime and what it is doing. */
export function readRuntimes(value: unknown): RuntimeEntry[] {
  return arr(value, "runtime.list").map((item, index) => readRuntime(item, `runtime.list[${index}]`))
}

/** `runtime.install`: the runtime as it now is. */
export function readInstalledRuntime(value: unknown): RuntimeEntry {
  return readRuntime(value, "runtime.install")
}

function readDefinition(value: unknown, at: string): WorkflowDefinition {
  const source = obj(value, at)
  const description = optStr(source, "description", at)
  return {
    name: str(source, "name", at),
    source: choice(source.source, SOURCES, `${at}.source`),
    enabled: bool(source, "enabled", at),
    ...(description === undefined ? {} : { description }),
    parameters: source.parameters === undefined ? [] : arr(source.parameters, `${at}.parameters`).map((item, index) => {
      const where = `${at}.parameters[${index}]`
      const parameter = obj(item, where)
      const required = optional(parameter, "required", bool, where)
      const text = optStr(parameter, "description", where)
      const fallback = optStr(parameter, "default", where)
      return {
        name: str(parameter, "name", where),
        ...(required === undefined ? {} : { required }),
        ...(text === undefined ? {} : { description: text }),
        ...(fallback === undefined ? {} : { default: fallback }),
      }
    }),
    valid: bool(source, "valid", at),
    issues: arr(source.issues, `${at}.issues`).map((issue, index) => typeof issue === "string" ? issue : fail(`${at}.issues[${index}]`, "a string")),
  }
}

/** `workflow.list`: the definitions a workspace sees, and whether later ones were left out. */
export function readWorkflowListing(value: unknown): WorkflowListing {
  const at = "workflow.list"
  const source = obj(value, at)
  return {
    definitions: arr(source.definitions, `${at}.definitions`).map((item, index) => readDefinition(item, `${at}.definitions[${index}]`)),
    truncated: bool(source, "truncated", at),
  }
}

/** `workflow.start`: the run it started. */
export function readStartedRun(value: unknown): string {
  return str(obj(value, "workflow.start"), "run_id", "workflow.start")
}

function readRun(value: unknown, at: string): WorkflowRun {
  const source = obj(value, at)
  const params = obj(source.params, `${at}.params`)
  const endedAt = optStr(source, "ended_at", at)
  return {
    runId: str(source, "run_id", at),
    name: str(source, "name", at),
    source: choice(source.source, SOURCES, `${at}.source`),
    cwd: str(source, "cwd", at),
    params: Object.fromEntries(Object.keys(params).map((key) => [key, str(params, key, `${at}.params`)])),
    createdAt: str(source, "created_at", at),
    ...(endedAt === undefined ? {} : { endedAt }),
    state: choice(source.state, RUN_STATES, `${at}.state`),
    stages: arr(source.stages, `${at}.stages`).map((item, index) => {
      const where = `${at}.stages[${index}]`
      const stage = obj(item, where)
      const sessionId = optStr(stage, "session_id", where)
      const result = optStr(stage, "result_text", where)
      const reason = optStr(stage, "reason", where)
      return {
        id: str(stage, "id", where),
        state: choice(stage.state, STAGE_STATES, `${where}.state`),
        ...(sessionId === undefined ? {} : { sessionId }),
        ...(result === undefined ? {} : { result }),
        ...(reason === undefined ? {} : { reason }),
      }
    }),
    log: arr(source.log, `${at}.log`).map((item, index) => {
      const entry = obj(item, `${at}.log[${index}]`)
      return { at: str(entry, "at", `${at}.log[${index}]`), message: str(entry, "message", `${at}.log[${index}]`) }
    }),
  }
}

/** `workflow.status` without a run: every stored run. */
export function readWorkflowRuns(value: unknown): WorkflowRun[] {
  return arr(value, "workflow.status").map((item, index) => readRun(item, `workflow.status[${index}]`))
}

/** `workflow.stop`: the run as it settled. */
export function readStoppedRun(value: unknown): WorkflowRun {
  return readRun(value, "workflow.stop")
}

/** Whether a run can still change. */
export function runActive(run: WorkflowRun): boolean {
  return run.state === "running" || run.state === "stopping"
}

/** The user `workflow` Settings document as read, with the revision a write replaces. */
export type WorkflowSettings = { revision: string; document: Json }

export function readWorkflowSettings(value: unknown): WorkflowSettings {
  const source = obj(value, "settings.read")
  return { revision: str(source, "revision", "settings.read"), document: obj(source.document, "settings.read.document") }
}

/**
 * `document` with `projectEnabled[cwd][name]` set and every other member kept
 * as read: the member is user-only, so the Workflow owner refuses to write it
 * and the client writes the whole document through `settings.update`.
 */
export function withProjectEnabled(document: Json, cwd: string, name: string, enabled: boolean): Json {
  const projects = document.projectEnabled === undefined ? {} : obj(document.projectEnabled, "projectEnabled")
  const workspace = projects[cwd] === undefined ? {} : obj(projects[cwd], "projectEnabled[cwd]")
  return { ...document, projectEnabled: { ...projects, [cwd]: { ...workspace, [name]: enabled } } }
}
