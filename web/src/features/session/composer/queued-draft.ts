import { unlinkMentions } from "../../../mentions"
import type { ImageBlock, QueuedInput } from "../../../rpc/protocol"
import type { ComposerDraft } from "./composer-drafts"

function imageBlock(block: Record<string, unknown>): ImageBlock | undefined {
  const source = block.source
  if (block.type !== "image" || typeof source !== "object" || source === null) return undefined
  const { type, mediaType, data } = source as Record<string, unknown>
  return type === "base64" && typeof mediaType === "string" && typeof data === "string" ? { type: "image", source: { type: "base64", mediaType, data } } : undefined
}

/**
 * Puts withdrawn queued messages back into `draft`, ahead of what it holds: their words, with file
 * links as `@path` mentions again, and their images as attachments.
 */
export function restoreQueued(draft: ComposerDraft, inputs: readonly QueuedInput[]): void {
  const texts: string[] = []
  for (const input of inputs) {
    const words = input.user.content.flatMap((block) => block.type === "text" && typeof block.text === "string" ? [block.text] : []).join("\n")
    const { text, mentions } = unlinkMentions(words)
    if (text.trim() !== "") texts.push(text)
    draft.mentions = [...draft.mentions, ...mentions.filter((mention) => !draft.mentions.some((known) => known.label === mention.label && known.path === mention.path))]
    for (const block of input.user.content) {
      const image = imageBlock(block)
      if (image !== undefined) draft.images = [...draft.images, { id: ++draft.nextId, url: `data:${image.source.mediaType};base64,${image.source.data}`, block: image }]
    }
  }
  if (texts.length > 0) draft.text = [...texts, draft.text].filter((part) => part !== "").join("\n\n")
}
