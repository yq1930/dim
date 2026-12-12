import type { Component } from "vue"
import type { Mermaid } from "mermaid"

let loading: Promise<Component> | undefined

/**
 * markstream-vue, fetched once. Startup calls this to warm the chunk; destructuring only
 * the exports used keeps Rollup tree-shaking the package (a bare `import()` or
 * `module => module.default` kept all of it).
 */
export function loadMarkdownRenderer(): Promise<Component> {
  return loading ??= import("markstream-vue").then(({ default: renderer, setMermaidLoader }) => {
    setMermaidLoader(loadMermaid)
    return renderer
  })
}

/** A design token's value on <html>, as styles/global.css writes it: each one read here is a hex in both themes. */
function token(name: string): string {
  return getComputedStyle(document.documentElement).getPropertyValue(name).trim()
}

/**
 * Mermaid draws in its stock themes, lavender in light and grey in dark. markstream heads each
 * diagram with an init directive naming one of them ("default" or "dark"); that becomes the base
 * theme on our tokens: nodes in the accent tint ringed in lake blue, lines in the muted ink, on
 * the card. A diagram that brings its own directive keeps it.
 */
function onLake(code: string): string {
  return code.replace(/^%%\{init: (\{.*?\})\}%%\n/, (directive, json: string) => {
    const init = JSON.parse(json) as { theme?: string }
    if (init.theme !== "default" && init.theme !== "dark") return directive
    const ink = token("--foreground")
    const themeVariables = {
      darkMode: init.theme === "dark",
      background: token("--card"),
      primaryColor: token("--accent"), primaryBorderColor: token("--primary"), primaryTextColor: ink,
      secondaryColor: token("--muted"), tertiaryColor: token("--background"),
      lineColor: token("--muted-foreground"), textColor: ink,
      noteBkgColor: token("--muted"), noteBorderColor: token("--primary"), noteTextColor: ink,
    }
    return `%%{init: ${JSON.stringify({ ...init, theme: "base", themeVariables })}}%%\n`
  })
}

async function loadMermaid(): Promise<Mermaid> {
  const { default: mermaid } = await import("mermaid")
  return { ...mermaid, render: (id, code, container) => mermaid.render(id, onLake(code), container) }
}
