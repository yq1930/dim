/**
 * Focuses a prompt card itself (it carries tabindex -1), never one of its buttons: the card answers
 * keys through its own guard, and a focused button would take Enter or Space without it. Focus moves
 * only where it is free, because it left with the composer the card replaced or was never placed,
 * so a card never takes it from a field the operator is typing in elsewhere.
 */
export function takeFocus(card: HTMLElement | undefined): void {
  const doc = card?.ownerDocument
  if (card === undefined || doc == null) return
  const active = doc.activeElement
  if (active !== null && active !== doc.body && !card.contains(active)) return
  card.focus({ preventScroll: true })
}
