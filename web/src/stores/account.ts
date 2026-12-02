import { ref } from "vue"
import { defineStore } from "pinia"
import { readManagement, readUsage } from "../rpc/management"
import { useConnectionStore } from "./connection"

/** The signed-in Dim account as the sidebar names it: who, and on what plan. */
export const useAccountStore = defineStore("account", () => {
  const connection = useConnectionStore()
  const name = ref<string>()
  const plan = ref<string>()
  const loaded = ref(false)

  /** Reads the account provider's identity and plan. A setup without one, or signed out, leaves both unset. */
  async function refresh(): Promise<void> {
    try {
      const view = await connection.client.call("provider.management", {}, readManagement)
      const provider = view.providers.find((candidate) => candidate.credentialAuthority === "account")
      const state = provider?.account?.state
      name.value = state?.authenticated ? state.identity?.name ?? state.identity?.email ?? state.preview : undefined
      plan.value = name.value === undefined || provider === undefined ? undefined
        : (await connection.client.call("account.usage", { providerId: provider.providerId }, readUsage)).plan?.name
    } catch {
      name.value = undefined
      plan.value = undefined
    } finally { loaded.value = true }
  }

  return { name, plan, loaded, refresh }
})
