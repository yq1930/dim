import "markstream-vue/index.css"
// KaTeX writes each formula twice, MathML for screen readers and HTML to see; its stylesheet hides the first.
import "katex/dist/katex.min.css"
import "./styles/global.css"
import "./styles/controls.css"
import "./styles/settings.css"
import { createApp, watch } from "vue"
import { createPinia } from "pinia"
import AppRoot from "./app/AppRoot.vue"
import { vTooltip } from "./components/tooltip"
import { loadMarkdownRenderer } from "./components/markdown-renderer"
import { i18n, setAppLocale } from "./i18n"
import { router } from "./router"
import { exchangeBootstrapToken } from "./rpc/client"
import { overlayTitleBar } from "./desktop"
import { useAppearanceStore } from "./stores/appearance"
import { useConnectionStore } from "./stores/connection"
import { useUiStore } from "./stores/ui"

watch(i18n.global.locale, (locale) => { document.documentElement.lang = locale }, { immediate: true })
if (overlayTitleBar) document.documentElement.dataset.titlebar = "overlay"
const pinia = createPinia()
useUiStore(pinia)

void Promise.all([exchangeBootstrapToken(), setAppLocale(useAppearanceStore(pinia).language || navigator.language)]).then(() => {
  const { client } = useConnectionStore(pinia)
  client.start()
  // Sleep, a network change or a hidden window can leave the socket dead
  // without a close event: check it as soon as the page is back.
  const probe = () => client.probe()
  window.addEventListener("online", probe)
  window.addEventListener("focus", probe)
  document.addEventListener("visibilitychange", () => {
    if (document.visibilityState === "visible") probe()
  })
  createApp(AppRoot).use(pinia).use(i18n).use(router).directive("tooltip", vTooltip).mount("#app")
  setTimeout(() => void loadMarkdownRenderer(), 0)
}).catch((cause: unknown) => {
  console.error(cause)
  const host = document.querySelector("#app")
  if (host) host.textContent = i18n.global.t("connection.workspaceBootFailed")
  void window.__TAURI__?.core.invoke("workspace_boot_failed").catch(() => undefined)
})
