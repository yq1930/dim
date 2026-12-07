import type { WorkflowRunState, WorkflowStageState } from "../../rpc/workflow"

type Tone = "primary" | "success" | "warning" | "danger" | undefined

/** The badge tone of a run state; an absent tone is the neutral badge. */
export const RUN_TONE: Record<WorkflowRunState, Tone> = {
  running: "primary",
  stopping: "warning",
  completed: "success",
  failed: "danger",
  stopped: undefined,
  interrupted: "warning",
}

export const STAGE_TONE: Record<WorkflowStageState, Tone> = {
  waiting: undefined,
  launching: "primary",
  running: "primary",
  completed: "success",
  failed: "danger",
  stopped: undefined,
  skipped: undefined,
  lost: "danger",
}

/** Bytes as MB with one decimal, the unit a runtime download is counted in. */
export function megabytes(bytes: number): string {
  return (bytes / 1_000_000).toFixed(1)
}
