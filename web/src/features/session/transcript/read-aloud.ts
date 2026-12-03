/**
 * Read aloud for a turn's reply, with the browser's speech synthesis. One reply
 * speaks at a time: starting another stops the one speaking.
 */
export function readAloudSupported(): boolean {
  return typeof window !== "undefined" && "speechSynthesis" in window && typeof SpeechSynthesisUtterance === "function"
}

/** A reply's Markdown as it should sound: code blocks, images, link targets and markup left out. */
export function speakableText(markdown: string): string {
  return markdown
    .replace(/```[\s\S]*?(```|$)/g, " ")
    .replace(/`([^`]*)`/g, "$1")
    .replace(/!\[[^\]]*\]\([^)]*\)/g, " ")
    .replace(/\[([^\]]*)\]\([^)]*\)/g, "$1")
    .replace(/^\s{0,3}(#{1,6}|>|[-*+]|\d+\.)\s+/gm, "")
    .replace(/[*_~|#>]+/g, " ")
    .replace(/\s+/g, " ")
    .trim()
}

/** Speaks `text`, stopping what was speaking; `done` runs once it ends, is stopped or fails. */
export function speak(text: string, done: (failed: boolean) => void): void {
  const synth = window.speechSynthesis
  synth.cancel()
  const utterance = new SpeechSynthesisUtterance(text)
  utterance.lang = /[\u3400-\u9fff]/.test(text) ? "zh-CN" : "en-US"
  utterance.onend = () => done(false)
  utterance.onerror = (event) => done(event.error !== "canceled" && event.error !== "interrupted")
  synth.speak(utterance)
}

export function stopSpeaking(): void {
  window.speechSynthesis.cancel()
}
