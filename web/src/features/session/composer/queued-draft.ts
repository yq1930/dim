import { unlinkMentions } from "../../../mentions"
import type { QueuedInput } from "../../../rpc/protocol"
import { imageBlock } from "../../../rpc/read-events"
import type { ComposerDraft } from "./composer-drafts"

/**
 * Puts withdrawn queued messages back into `draft`, ahead of what it holds: their words, with file
 * links as `@path` mentions again, and their images as attachments.
 */
export function restoreQueued(draft: ComposerDraft, inputs: readonly QueuedInput[]): void {
  const texts: string[] = []
  for (const input of inputs) {
    // The operator's own words: a loaded Skill's block stays out, and its `$skill:` reference loads it again on resend.
    const { text, mentions } = unlinkMentions(input.text)
    if (text.trim() !== "") texts.push(text)
    draft.mentions = [...draft.mentions, ...mentions.filter((mention) => !draft.mentions.some((known) => known.label === mention.label && known.path === mention.path))]
    for (const block of input.user.content) {
      const image = imageBlock(block)
      if (image !== undefined) draft.images = [...draft.images, { id: ++draft.nextId, url: `data:${image.source.mediaType};base64,${image.source.data}`, block: image }]
    }
  }
  if (texts.length > 0) draft.text = [...texts, draft.text].filter((part) => part !== "").join("\n\n")
}
