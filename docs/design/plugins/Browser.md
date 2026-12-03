# Browser

Status: Implemented as a built-in Rust plugin in `dim-app-server`. Language: Rust. Scope: [ADR 002](../../adr/002-plugin-scope.md) (Session).

Browser is a Session plugin that gives the model one tool, `browser`, which drives a headless Chromium-family browser (Chrome, Chromium, Edge or Brave) over the DevTools protocol. It lets the agent check a page the way a person would: open the app the user is building on a local dev server, read its text and controls, click and type, see console errors and take a screenshot. Browser writes no Timeline event: every call and result is already a tool call fact.

## 1. Structure

| Part | Scope | Depends on | Provides |
| --- | --- | --- | --- |
| `browser` | Process, when a home exists | `partRegistry` | Registers the Session part `Browser` |
| `Browser` | Session | `toolRegistry` | Registers `browser`; owns the Session's browser process; provides no name |

Browser is a built-in process row in the App Server, next to [Web](Web.md). It adds no host port and no registry.

## 2. Data and state

The Session part holds one browser at most: the child process, a temporary profile directory, one DevTools connection, the page it attached to and the page's console buffer (the last 200 messages, plus the errors not yet reported). All of it is memory and I/O resources; none of it is rebuilt from the Timeline. After a reload or restart the next `open` starts a new browser.

The browser starts on the first `open` and closes when the Session closes, when the part unloads, or after ten minutes without a call. Closing kills the process and deletes the profile directory. The profile is new for each browser, so the page has no cookies, sign-ins or history.

The executable is the one `DIMCODE_BROWSER` names, else the first installed Chrome, Chromium, Edge or Brave in the platform's usual places or on `PATH`.

## 3. Flows

A call is admitted by Approval and Permission like any `network` tool, then:

| Action | What happens | Result |
| --- | --- | --- |
| `open` | Starts the browser if needed, navigates to the `http`/`https` URL (a URL without a scheme gets `http://`), waits for `document.readyState` to be `complete` (at most 15 s) and 400 ms more | The page |
| `read` | — | The page |
| `click` | Finds the element, scrolls it into view, clicks it, waits as after `open` | The page |
| `type` | Finds and focuses the field (or takes the focused element), selects its content, inserts the text; with `submit`, presses Enter and waits | The page |
| `screenshot` | Captures the visible 1280×800 viewport as JPEG (quality 75, else 40 to fit the tool image limit) | One text line and one image block |
| `console` | — | The console buffer, oldest first; clears the unreported errors |

"The page" is its URL and title, its visible text (cut at 20,000 characters), up to 60 visible controls with their labels, and the console errors since the last report (up to 10, with a pointer to `console` for more).

An element is found by `selector` (CSS) or by `target`: the visible control whose label, text, value, placeholder, title or name equals the target, else the one with the shortest text that contains it. A label resolves to its control.

Calls on one Session run one at a time. A call without an open page other than `open` fails and says to open a URL first.

## 4. Timing and conflicts

| Scenario | Outcome | Owner |
| --- | --- | --- |
| Call cancelled | The call settles as cancelled; the browser stays for the next call | ToolExecutor, Browser |
| The browser exits or its connection closes | The next `open` starts a new one; other actions say to open a URL first | Browser |
| Session closes or the part unloads | The browser process is killed and its profile deleted | Browser |
| Process restart mid-call | ToolExecutor settles the committed call as not surviving recovery | ToolExecutor |

## 5. Context mapping

| The model sees | Form | Position |
| --- | --- | --- |
| `browser` name, description and input schema | Tool declaration | Adopted `context/configured.tools` when the Session mounts it |
| The page, console text, errors | `ToolResult.content` text | Tool result position of the call |
| The screenshot | `ToolResult.content` image block | Same; a model without vision input gets the usual placeholder from ModelProvider |

### 5.1 Model-facing texts

| Text | Class |
| --- | --- |
| The description's sentences stating what each action does and returns, and that the browser has no cookies or sign-ins and keeps its page | Protocol |
| The page format: the `Opened`/`Page`/`Clicked … on`/`Typed into … on` heading, `Title:`, `Controls (n):`, `New console errors (n):` and `[Page text cut at 20000 characters.]` | Protocol: the result format |
| `No page is open. Use action open with a URL first.` and `… use action console for the rest.` | Protocol: the handles the model acts on |
| Page text, control labels and console messages | The page's own content, carried as material |

## 6. Interfaces

| Interface | Kind | Purpose |
| --- | --- | --- |
| `browser` | Tool registered with `toolRegistry` (Session), risk `network` | `{action: "open" \| "read" \| "click" \| "type" \| "screenshot" \| "console", url?, target?, selector?, text?, submit?}` |
| `DIMCODE_BROWSER` | Environment variable of the App Server process | The browser executable to use |

Argument errors, a missing browser, navigation failures and elements not found are `ToolResult`s with `isError: true` and a sentence the model can act on.

## 7. Security

- Admission: `browser` declares `network`; every call passes Approval and Permission (read-only denies, workspace-write asks, FullAccess allows).
- Only `http` and `https` URLs open, so the tool cannot read local files through `file:`.
- No ambient authority: a new, empty profile per browser; no cookies, saved sign-ins, extensions or sync.
- Unlike `web_fetch`, private and loopback addresses are allowed: checking the user's local dev server is the purpose. The reach is the same as a command the agent could run, and admission controls it.
- Page scripts run inside the headless browser's sandbox; the tool itself runs only its own fixed scripts in the page.

## 8. Rule check

| Rule | How this document complies |
| --- | --- |
| Principles §4 rule 1 (commands for others' state) | Browser changes no other module's state; tool results are written by ToolExecutor. |
| Principles §4 rule 2 (handover) | Not applicable: Browser takes over no object; it only runs calls ToolExecutor hands it. |
| Principles §4 rule 3 (before callbacks only) | No intervention before a write; argument checks are inside the tool handler. |
| Principles §4 rule 4 (no business meaning in core) | No core change; the tool uses the generic tool registration contract. |
| Principles §4 rule 5 (batch) | Not applicable: Browser decides from call arguments, not from events. |
| Principles §4 rule 6 (context from handed-over events) | Results reach the model only as `step/tool-result` facts written by ToolExecutor. |
| Principles §4 rule 7 (public events and services only) | Browser uses only `toolRegistry`. |
| Principles §4 rule 8 (requirements to mechanism owners) | None raised; §9. |
| Principles §4 rule 9 (only facts later decisions use) | Browser writes no event; its state is memory and I/O resources. |
| Principles §1 (Capability and App Server boundary) | A built-in Session capability: the App Server process row `browser` and the Session part `Browser`, with no host port. |
| ADR 002 D1 (scope follows state) | Session scope: the browser belongs to one Session and nothing is shared across Sessions. |
| ADR 002 D2 (no wiring modules) | No wiring module. |
| ADR 002 D3 (dependencies follow scope) | Depends only on the Session's `toolRegistry`. |
| ADR 002 D4 (structural vs business configuration) | No business configuration; the executable comes from the environment. |
| ADR 002 D5 (language-neutral contracts) | The tool's contract is its schema and result format above. |

## 9. Requirements raised to mechanism owners

None.
