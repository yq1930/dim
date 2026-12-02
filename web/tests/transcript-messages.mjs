import assert from "node:assert/strict"
import { readFileSync } from "node:fs"
import { registerHooks, stripTypeScriptTypes } from "node:module"
import test, { after } from "node:test"
import { compileScript, parse } from "vue/compiler-sfc"
import { createRenderer, h, nextTick, ref } from "vue"

globalThis.Document = class {}
globalThis.ShadowRoot = class {}
globalThis.Element = class Element {}
globalThis.HTMLElement = class HTMLElement {}
globalThis.MouseEvent = class MouseEvent {}

const components = /\/(RowActionMenu|MessageContextMenu|TimelineAssistantMessage)\.vue$/
registerHooks({
  resolve(specifier, context, next) {
    if (specifier.endsWith("/stores/toast")) return { url: "data:text/javascript,export const useToastStore=()=>globalThis.transcriptToast", shortCircuit: true }
    if (specifier === "vue-i18n") return { url: "data:text/javascript,export const useI18n=()=>({t:key=>key})", shortCircuit: true }
    if (specifier.endsWith(".vue") && !components.test(specifier)) return { url: "data:text/javascript,export default {render:()=>null}", shortCircuit: true }
    try { return next(specifier, context) } catch (error) {
      if (specifier.startsWith(".") && !/\.(ts|vue)$/.test(specifier)) return next(`${specifier}.ts`, context)
      throw error
    }
  },
  load(url, context, next) {
    if (url.endsWith(".ts")) return { format: "module", source: stripTypeScriptTypes(readFileSync(new URL(url), "utf8"), { mode: "transform" }), shortCircuit: true }
    if (!components.test(url)) return next(url, context)
    const { descriptor } = parse(readFileSync(new URL(url), "utf8"))
    return { format: "module", source: stripTypeScriptTypes(compileScript(descriptor, { id: "transcript-messages-test", inlineTemplate: true }).content, { mode: "transform" }), shortCircuit: true }
  },
})

const { default: RowActionMenu } = await import("../src/components/RowActionMenu.vue")
const { default: MessageContextMenu } = await import("../src/features/session/transcript/MessageContextMenu.vue")
const { default: TimelineAssistantMessage } = await import("../src/features/session/transcript/TimelineAssistantMessage.vue")
const node = (type, text = "") => ({
  type, text, children: [], props: {}, parent: undefined, offsetHeight: 40,
  addEventListener() {}, focus() {},
  showModal() { this.props.open = true }, close() { this.props.open = false },
  querySelector() { return undefined }, getBoundingClientRect() { return { left: 0, right: 0, top: 0, bottom: 0 } },
  contains(child) { for (let at = child; at; at = at.parent) if (at === this) return true; return false },
})
const renderer = createRenderer({
  createElement: (type) => node(type), createText: (text) => node("text", text), createComment: (text) => node("comment", text),
  patchProp: (element, key, _, value) => { element.props[key] = value },
  setText: (element, text) => { element.text = text },
  setElementText: (element, text) => { element.text = text; element.children = [] },
  parentNode: (element) => element.parent,
  nextSibling: (element) => element.parent?.children[element.parent.children.indexOf(element) + 1],
  insert(element, parent, anchor) {
    if (element.parent) element.parent.children.splice(element.parent.children.indexOf(element), 1)
    parent.children.splice(anchor ? parent.children.indexOf(anchor) : parent.children.length, 0, element)
    element.parent = parent
  },
  remove(element) {
    if (element.parent) element.parent.children.splice(element.parent.children.indexOf(element), 1)
    element.parent = undefined
  },
})
const all = (element) => [element, ...element.children.flatMap(all)]
const text = (element) => (element.type === "comment" ? "" : element.text) + element.children.map(text).join("")
const buttons = (root) => all(root).filter((element) => element.type === "button")
const button = (root, label) => buttons(root).find((element) => text(element) === label || element.props["aria-label"] === label)
const flush = async () => { for (let index = 0; index < 8; index++) { await Promise.resolve(); await nextTick() } }

const copied = []
const previous = { window: globalThis.window, navigator: Object.getOwnPropertyDescriptor(globalThis, "navigator") }
globalThis.window = { isSecureContext: true, innerWidth: 1280, innerHeight: 800, getSelection: () => globalThis.transcriptSelection }
Object.defineProperty(globalThis, "navigator", { value: { clipboard: { writeText: async (text) => { copied.push(text) } } }, configurable: true, writable: true })
globalThis.transcriptToast = { pushes: [], push(toast) { this.pushes.push(toast) } }
after(() => {
  globalThis.window = previous.window
  if (previous.navigator) Object.defineProperty(globalThis, "navigator", previous.navigator)
  else delete globalThis.navigator
})

function mount(component, props, slots) {
  const root = node("root")
  const exposed = ref()
  const app = renderer.createApp({ render: () => h(component, { ...props, ref: exposed }, slots) })
  app.directive("tooltip", {})
  app.mount(root)
  return { root, exposed, app }
}
const part = (message, value) => Object.assign(node("text", value), { parent: message })
const selection = (value, anchor, focus) => ({ isCollapsed: false, anchorNode: anchor, focusNode: focus, toString: () => value })
const rightClick = (article) => Object.assign(new MouseEvent(), { currentTarget: article, target: null, clientX: 120, clientY: 240 })
const reply = { kind: "assistant", text: "# Result\n\nDone.", cut: 3 }

test("a right click on a reply copies the text selected in it, and no trigger of its own shows", async () => {
  const { root, exposed } = mount(MessageContextMenu, { quotable: false, branchable: false })
  await flush()
  assert.equal(buttons(root).length, 0)

  const message = node("article")
  globalThis.transcriptSelection = selection(" Done. Completed", part(message, "Done."), part(message, "Completed"))
  exposed.value.open(rightClick(message), reply)
  await flush()
  await button(root, "message.copySelection").props.onClick()
  assert.deepEqual(copied, ["Done. Completed"])
  assert.equal(globalThis.transcriptToast.pushes.at(-1).title, "timeline.copied")
})

test("a menu opened by a trigger keeps its button; an empty trigger slot leaves none", async () => {
  const items = () => h("button", "item")
  const own = mount(RowActionMenu, { label: "more" }, { default: items })
  await flush()
  assert.ok(button(own.root, "more"))
  assert.equal(buttons(own.root).length, 2)

  const none = mount(RowActionMenu, { label: "more" }, { default: items, trigger: () => [] })
  await flush()
  assert.equal(button(none.root, "more"), undefined)
  assert.equal(buttons(none.root).length, 1)
})

test("a reply's footer copies it as Markdown", async () => {
  const { root, app } = mount(TimelineAssistantMessage, { text: reply.text, final: true, messageId: "m1" })
  await flush()
  await button(root, "message.copyMarkdown").props.onClick()
  assert.equal(copied.at(-1), reply.text)
  app.unmount()
})
