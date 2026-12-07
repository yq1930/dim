import { ref } from "vue"
import { defineStore } from "pinia"
import { canChooseWorkspace, openSshHost, removeSshHost, saveSshHost, sshHosts, type SshHost, type SshHostInput } from "../desktop"
import { translate } from "../i18n"
import { useToastStore } from "./toast"

/** The SSH hosts of the desktop app, which opens each one's workspace in a window of its own. */
export const useSshHostsStore = defineStore("sshHosts", () => {
  const hosts = ref<SshHost[]>([])
  /** The hosts whose window is on its way. */
  const connecting = ref<string[]>([])
  /** Why a host's window did not open, by host id. */
  const failures = ref<Record<string, string>>({})

  async function refresh(): Promise<void> {
    if (!canChooseWorkspace) return
    try { hosts.value = await sshHosts() } catch { /* the list stays as it was */ }
  }

  async function open(id: string): Promise<void> {
    if (connecting.value.includes(id)) return
    connecting.value = [...connecting.value, id]
    const { [id]: _, ...rest } = failures.value
    failures.value = rest
    try {
      await openSshHost(id)
    } catch (cause) {
      const failure = cause instanceof Error ? cause.message : String(cause)
      failures.value = { ...failures.value, [id]: failure }
      const name = hosts.value.find((host) => host.id === id)?.name ?? id
      useToastStore().push({ tone: "danger", title: translate("ssh.failed", { name }), description: failure })
    } finally {
      connecting.value = connecting.value.filter((other) => other !== id)
      void refresh()
    }
  }

  async function save(input: SshHostInput): Promise<SshHost> {
    const saved = await saveSshHost(input)
    await refresh()
    return saved
  }

  async function remove(id: string): Promise<void> {
    await removeSshHost(id)
    const { [id]: _, ...rest } = failures.value
    failures.value = rest
    await refresh()
  }

  return { hosts, connecting, failures, refresh, open, save, remove }
})
