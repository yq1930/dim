import type { ParsedNode } from "markstream-vue"

/** GitHub's five alert kinds, each drawn as the markstream admonition that carries its colour. */
export const ALERT_KINDS = { note: "note", tip: "tip", important: "important", warning: "warning", caution: "danger" } as const
export type AlertKind = keyof typeof ALERT_KINDS

const MARKER = /^\[!(note|tip|important|warning|caution)\][ \t]*([^\n]*)(?:\n|$)/i

type Node = ParsedNode & { children?: ParsedNode[], content?: string }

/**
 * `> [!NOTE]` and its four siblings, as GitHub draws them: a blockquote whose first line is the
 * marker becomes an admonition titled by `titles`. Text after the marker on its line, as Obsidian
 * writes it, is the title instead. Only top-level quotes count, as on GitHub; a marker that is
 * still streaming in stays a quote until it closes.
 */
export function githubAlerts(nodes: ParsedNode[], titles: (kind: AlertKind) => string): ParsedNode[] {
  return nodes.map(node => alert(node as Node, titles) ?? node)
}

function alert(quote: Node, titles: (kind: AlertKind) => string): ParsedNode | undefined {
  if (quote.type !== "blockquote") return undefined
  const [paragraph, ...rest] = (quote.children ?? []) as Node[]
  if (paragraph?.type !== "paragraph") return undefined
  const [text, ...inline] = (paragraph.children ?? []) as Node[]
  if (text?.type !== "text" || typeof text.content !== "string") return undefined
  const match = MARKER.exec(text.content)
  if (match === null) return undefined
  const [marker, name = "", after = ""] = match
  const kind = name.toLowerCase() as AlertKind
  // A title is the rest of the marker's line, and only when that line is plain text throughout.
  const whole = marker.endsWith("\n") || inline.length === 0
  const title = whole && after.trim() !== "" ? after.trim() : titles(kind)
  const remaining = text.content.slice(whole ? marker.length : marker.length - after.length)
  const lead = remaining === "" ? inline : [{ ...text, content: remaining }, ...inline]
  const body = lead.length === 0 ? rest : [{ ...paragraph, children: lead as ParsedNode[] }, ...rest]
  return { type: "admonition", kind: ALERT_KINDS[kind], title, children: body as ParsedNode[], raw: quote.raw } as ParsedNode
}
