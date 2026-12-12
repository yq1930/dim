import { computed, onBeforeUnmount, watch } from "vue"
import { useSessionState } from "../features/sidebar/session-state"
import { canChooseWorkspace, keepAwake } from "../desktop"
import { usePreferencesStore } from "../stores/preferences"
import { useSessionsStore } from "../stores/sessions"

/**
 * While a Session runs, the desktop app keeps the computer from idle-sleeping,
 * as Claude Code's "Keep computer awake while Claude works" does; one waiting
 * on the operator does not count.
 */
export function useKeepAwake(): void {
  if (!canChooseWorkspace) return
  const preferences = usePreferencesStore()
  const sessions = useSessionsStore()
  const stateOf = useSessionState()
  const active = computed(() => preferences.keepAwake && sessions.summaries.some((session) => stateOf(session) === "running"))
  watch(active, (value) => keepAwake(value), { immediate: true })
  // A scheduled task's run shows only in the directory, which useBackgroundRuns reads meanwhile.
  onBeforeUnmount(() => keepAwake(false))
}
