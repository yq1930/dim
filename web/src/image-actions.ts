import { useI18n } from "vue-i18n"
import { saveFile } from "./desktop"
import { useToastStore } from "./stores/toast"

/**
 * Copying and saving a picture shown on the page: a reply's image or a file
 * the files panel shows. The bytes are read again from the picture's address,
 * so a picture from a site that does not allow it can fail; the caller says so.
 */

/** Whether this page may put a picture on the clipboard: only a secure page can. */
export function canCopyImage(): boolean {
  return window.isSecureContext && typeof ClipboardItem !== "undefined" && typeof navigator.clipboard?.write === "function"
}

/**
 * Copies the picture at `src` as PNG, the type every clipboard takes. Call it
 * within the click: the write starts at once and the bytes follow.
 */
export function copyImage(src: string): Promise<void> {
  return navigator.clipboard.write([new ClipboardItem({ "image/png": readImage(src).then((blob) => asPng(blob, src)) })])
}

/** Saves the picture at `src` under a name from its address; the name it went to, or undefined when cancelled. */
export async function saveImage(src: string, fallbackName: string): Promise<string | undefined> {
  const blob = await readImage(src)
  return saveFile(imageName(src, blob.type, fallbackName), blob)
}

/** The two picture actions of a right-click menu, each reporting how it went. */
export function useImageActions() {
  const { t } = useI18n()
  const toast = useToastStore()
  return {
    canCopy: canCopyImage(),
    /** Starts the write at once, within the click. */
    copy(src: string): void {
      copyImage(src).then(
        () => { toast.push({ tone: "success", title: t("image.copied") }) },
        () => { toast.push({ tone: "danger", title: t("image.copyFailed") }) },
      )
    },
    async save(src: string, fallbackName: string): Promise<void> {
      try {
        const saved = await saveImage(src, fallbackName)
        if (saved !== undefined) toast.push({ tone: "success", title: t("image.saved"), description: saved })
      } catch {
        toast.push({ tone: "danger", title: t("image.saveFailed") })
      }
    },
  }
}

/** A `data:` address decodes here: the page's content policy lets `fetch` reach only its own origin. */
function inlineImage(src: string): Blob | undefined {
  const match = /^data:([^;,]*)((?:;[^;,]*)*),([\s\S]*)$/.exec(src)
  if (match === null) return undefined
  const [, type = "", parameters = "", payload = ""] = match
  if (!parameters.split(";").includes("base64")) return new Blob([decodeURIComponent(payload)], { type })
  const binary = atob(payload)
  const bytes = new Uint8Array(binary.length)
  for (let index = 0; index < binary.length; index += 1) bytes[index] = binary.charCodeAt(index)
  return new Blob([bytes], { type })
}

async function readImage(src: string): Promise<Blob> {
  const inline = inlineImage(src)
  if (inline !== undefined) return inline
  const response = await fetch(src)
  if (!response.ok) throw new Error(`HTTP ${response.status}`)
  return response.blob()
}

/** `src` decodes a `data:` picture as it is: the desktop shell's content policy allows no `blob:` pictures. */
async function asPng(blob: Blob, src: string): Promise<Blob> {
  if (blob.type === "image/png") return blob
  const url = src.startsWith("data:") ? undefined : URL.createObjectURL(blob)
  try {
    const image = new Image()
    image.src = url ?? src
    await image.decode()
    const canvas = document.createElement("canvas")
    canvas.width = image.naturalWidth || 1024
    canvas.height = image.naturalHeight || 1024
    canvas.getContext("2d")?.drawImage(image, 0, 0, canvas.width, canvas.height)
    return await new Promise<Blob>((resolve, reject) => canvas.toBlob((png) => png === null ? reject(new Error("PNG encoding failed")) : resolve(png), "image/png"))
  } finally {
    if (url !== undefined) URL.revokeObjectURL(url)
  }
}

const EXTENSIONS: Record<string, string> = { "image/png": "png", "image/jpeg": "jpg", "image/gif": "gif", "image/webp": "webp", "image/svg+xml": "svg", "image/avif": "avif", "image/bmp": "bmp" }

/** The last part of the address when it names a file, else `fallbackName`, with the extension of its type. */
function imageName(src: string, type: string, fallbackName: string): string {
  let last = ""
  if (!src.startsWith("data:")) {
    try { last = decodeURIComponent(new URL(src, window.location.href).pathname.split("/").at(-1) ?? "") } catch { last = "" }
  }
  const base = (last === "" ? fallbackName : last).replace(/[\\/:*?"<>|\u0000-\u001f]/g, " ").trim()
  const extension = EXTENSIONS[type.split(";")[0]?.trim() ?? ""]
  if (extension === undefined || /\.[a-z0-9]{2,5}$/i.test(base)) return base === "" ? "image" : base
  return `${base === "" ? "image" : base}.${extension}`
}
