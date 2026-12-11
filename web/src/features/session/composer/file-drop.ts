/**
 * Whether a drag carries files from outside the page, the only drag a Session pane takes as attachments.
 * A picture or link dragged out of the page lists files too, so a drag that started here is never one.
 */
let pageDrag = false
if (typeof document !== "undefined") {
  document.addEventListener("dragstart", () => { pageDrag = true }, true)
  // `pointermove` fires only once a drag is over; it clears a source that never sent `dragend`.
  for (const type of ["dragend", "drop", "pointermove"]) document.addEventListener(type, () => { pageDrag = false }, true)
}

export function carriesFiles(event: DragEvent): boolean {
  return !pageDrag && [...(event.dataTransfer?.types ?? [])].includes("Files")
}
