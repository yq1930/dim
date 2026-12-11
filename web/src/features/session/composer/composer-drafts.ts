import { getCurrentInstance, reactive, type App } from "vue"
import type { FileMention } from "../../../mentions"
import type { DraftFile, ImageBlock } from "../../../rpc/protocol"

export type ComposerDraft = {
  text: string
  mentions: FileMention[]
  images: Array<{ id: number; url: string; block: ImageBlock }>
  pastes: Array<{ id: number; text: string }>
  files: Array<DraftFile & { id: number }>
  nextId: number
  reading: number
  sending: boolean
  error: string
}
type Store = { drafts: Map<string, ComposerDraft>; kept: Map<string, object> }
const applications = new WeakMap<App, Store>()
export function createComposerDraft(): ComposerDraft {
  return reactive({ text: "", mentions: [], images: [], pastes: [], files: [], nextId: 0, reading: 0, sending: false, error: "" })
}
export function useComposerDrafts() {
  const app = getCurrentInstance()!.appContext.app
  let store = applications.get(app)
  if (!store) { store = { drafts: new Map(), kept: new Map() }; applications.set(app, store) }
  const { drafts, kept } = store
  return {
    get(key: string): ComposerDraft {
      let draft = drafts.get(key)
      if (!draft) { draft = createComposerDraft(); drafts.set(key, draft) }
      return draft
    },
    /**
     * What a Session's prompt cards, queue editor, `/btw` answer and transcript hold while another
     * page shows, under a `session:<id>:` key: made reactive on first use and kept as drafts are.
     */
    keep<T extends object>(key: string, create: () => T): T {
      let value = kept.get(key) as T | undefined
      if (!value) { value = reactive(create()) as T; kept.set(key, value) }
      return value
    },
    forget(key: string): void {
      kept.delete(key)
    },
    discardSession(sessionId: string): void {
      for (const records of [drafts, kept]) for (const key of records.keys()) if (key.startsWith(`session:${sessionId}:`)) records.delete(key)
    },
  }
}
