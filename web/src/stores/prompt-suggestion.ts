import { ref } from "vue"
import { defineStore } from "pinia"
import { readPromptSuggestionSetting, type PromptSuggestionSetting } from "../rpc/general-settings"
import { useConnectionStore } from "./connection"

/** The daemon's `prompt-suggestion` switch (PromptSuggestion §10), as the general settings show it. */
export const usePromptSuggestionStore = defineStore("prompt-suggestion", () => {
  const setting = ref<PromptSuggestionSetting>()
  const error = ref("")

  /** Reads the switch; a daemon that cannot read or write the source shows no row. */
  async function load(): Promise<void> {
    const connection = useConnectionStore()
    if (!connection.supports("settings.read") || !connection.supports("settings.update")) return
    try {
      setting.value = await connection.client.call("settings.read", { source: "prompt-suggestion", scope: "user" }, readPromptSuggestionSetting)
    } catch {
      setting.value = undefined
    }
  }

  async function setEnabled(enabled: boolean): Promise<void> {
    const current = setting.value
    if (current === undefined) return
    error.value = ""
    try {
      setting.value = await useConnectionStore().client.call("settings.update", { source: "prompt-suggestion", scope: "user", expectedRevision: current.revision, document: { enabled, maxChars: current.maxChars } }, readPromptSuggestionSetting)
    } catch (cause) {
      error.value = cause instanceof Error ? cause.message : String(cause)
    }
  }

  return { setting, error, load, setEnabled }
})
