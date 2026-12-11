/**
 * Moves focus among the items of an open menu with ↑/↓ (wrapping at the ends) and Home/End, the
 * keys a menu answers to. Only `menu`'s own items count: a submenu inside it moves on its own. In a
 * text field Home and End keep moving the caret. True when the key moved focus.
 */
export function moveInMenu(event: KeyboardEvent, menu: HTMLElement): boolean {
  const field = event.target instanceof HTMLInputElement || event.target instanceof HTMLTextAreaElement
  if (!(event.key === "ArrowDown" || event.key === "ArrowUp" || (!field && (event.key === "Home" || event.key === "End")))) return false
  const items = [...menu.querySelectorAll<HTMLElement>('[role^="menuitem"]')].filter((item) => item.closest('[role="menu"]') === menu && !item.matches(":disabled"))
  if (items.length === 0) return false
  event.preventDefault()
  const at = items.indexOf(event.target as HTMLElement)
  const down = event.key === "ArrowDown"
  const next = event.key === "Home" ? 0
    : event.key === "End" ? items.length - 1
      : at < 0 ? (down ? 0 : items.length - 1)
        : (at + (down ? 1 : -1) + items.length) % items.length
  items[next]?.focus()
  return true
}
