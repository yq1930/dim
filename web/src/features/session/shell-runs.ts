import { getCurrentInstance, reactive, type App } from "vue"
import { MAIN_BRANCH } from "../../rpc/protocol"
import { readShellProgress, readShellResult, type ShellMode, type ShellResult } from "../../rpc/shell"
import { useConnectionStore } from "../../stores/connection"

/** A run started here. A `!` run leaves once its record is in the timeline; a `!!` run, or one whose record failed, stays until dismissed. */
export type ShellRun = {
  runId: string
  command: string
  mode: ShellMode
  /** The output streamed so far; the reply's output replaces it. */
  output: string
  stopping: boolean
  result?: ShellResult
  error?: string
}

/** Streamed output kept per run; the start of a longer one is dropped. */
const OUTPUT_CHARS = 200_000
/** `shell.run` replies when the command exits, which has no time limit. */
const RUN_TIMEOUT_MS = 2_147_483_647
const applications = new WeakMap<App, Record<string, ShellRun[]>>()

/** Shell mode runs (`!command` and `!!command`) of each Session, as this window started them (ShellInput §3). */
export function useShellRuns() {
  const app = getCurrentInstance()!.appContext.app
  let table = applications.get(app)
  if (table === undefined) {
    table = reactive<Record<string, ShellRun[]>>({})
    applications.set(app, table)
  }
  const runs = table

  function of(sessionId: string): readonly ShellRun[] {
    return runs[sessionId] ?? []
  }

  function find(sessionId: string, runId: string): ShellRun | undefined {
    return runs[sessionId]?.find((run) => run.runId === runId)
  }

  function busy(sessionId: string): boolean {
    return of(sessionId).some((run) => run.result === undefined && run.error === undefined)
  }

  function dismiss(sessionId: string, runId: string): void {
    const list = runs[sessionId]
    if (list !== undefined) runs[sessionId] = list.filter((run) => run.runId !== runId)
  }

  async function run(sessionId: string, command: string, mode: ShellMode): Promise<void> {
    const runId = crypto.randomUUID()
    ;(runs[sessionId] ??= []).push({ runId, command, mode, output: "", stopping: false })
    try {
      const result = await useConnectionStore().client.call("shell.run", { sessionId, branchId: MAIN_BRANCH, runId, command, mode }, readShellResult, RUN_TIMEOUT_MS, (data) => {
        const item = find(sessionId, runId)
        if (item === undefined || item.result !== undefined) return
        const { text, skipped } = readShellProgress(data)
        const output = `${item.output}${skipped > 0 ? `\n… ${skipped} B …\n` : ""}${text}`
        item.output = output.length > OUTPUT_CHARS ? output.slice(-OUTPUT_CHARS) : output
      })
      if (mode === "record" && result.recordError === undefined) return dismiss(sessionId, runId)
      const item = find(sessionId, runId)
      if (item !== undefined) Object.assign(item, { result, output: result.output, stopping: false })
    } catch (cause) {
      const item = find(sessionId, runId)
      if (item !== undefined) Object.assign(item, { error: cause instanceof Error ? cause.message : String(cause), stopping: false })
    }
  }

  /** Rejects when the stop could not be sent; the run then keeps running. */
  async function stop(sessionId: string, runId: string): Promise<void> {
    const item = find(sessionId, runId)
    if (item === undefined || item.result !== undefined || item.error !== undefined || item.stopping) return
    item.stopping = true
    try {
      await useConnectionStore().client.call("shell.stop", { sessionId, runId }, () => undefined)
    } catch (cause) {
      item.stopping = false
      throw cause
    }
  }

  return { of, busy, run, stop, dismiss }
}
