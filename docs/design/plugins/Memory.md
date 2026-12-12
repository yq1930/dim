# Memory

Status: Implemented as a built-in Rust plugin in `lacus-app-server`. Language: Rust. Scope: [ADR 002](../../adr/002-plugin-scope.md) (process and Session). Reference: Claude Code's auto memory (one file per memory with front matter, a `MEMORY.md` index read at session start); DeepSeek Harness's secret mask.

Memory keeps facts that last across Sessions on this computer: who the user is, how they want the agent to work, what a project is doing and where outside resources are. Each memory is one Markdown file; a user folder holds memories that apply in every project and a project folder those of one project. A Session reads both folders' indexes when it starts and offers the model one tool, `memory`, to list, read, write and delete memories. Memory writes no Timeline event: the indexes enter context through prompt sources, and every tool call and result is already a tool call fact. Memory stays on this computer; nothing is sent anywhere but in the model requests that carry the context.

The same row owns the secret masking rule (§6): a pure function that masks keys, tokens and passwords, used when a memory is saved and by other outputs that leave the conversation. The Web workspace masks the transcript by the same rule.

## 1. Structure

| Part | Scope | Depends on | Provides |
| --- | --- | --- | --- |
| `memory` | Process | `settings`, `managementMethods`, `partRegistry` | The `memory` Settings source; the methods `memory.list`, `memory.read`, `memory.write`, `memory.delete` and `memory.clear`; the store under `<product home>/memory`; registers the Session part `Memory` |
| `Memory` | Session | `settings`, `toolRegistry`, `promptRegistry`, `sessionConfig` | The prompt sources `lacus/memory/instructions` and `lacus/memory/index`; the `memory` tool source: the tool while the source enables it |

Memory is a built-in process row in the App Server, registered when the process has a product home. Without one there is no store, and neither the methods nor the Session part exist.

## 2. Data and state

The `memory` Settings source has a user file only, `memory.json`:

| Member | Meaning |
| --- | --- |
| `enabled` (default `true`) | Whether Sessions read the indexes and offer the tool. User-only: only a client write changes it. |

The store, `<product home>/memory`, created with owner-only permissions:

| Path | Holds |
| --- | --- |
| `user/<name>.md` | A user memory |
| `projects/<key>/<name>.md` | A memory of one project. `<key>` is the project directory's name (letters and digits kept, others `-`, at most 40) and the first 12 hex digits of the SHA-256 of its path |
| `…/MEMORY.md` | A folder's index, written after each write or delete; removed when the folder has no memory |

A project is the main worktree of the Git repository that holds the Session's directory, so every worktree and subdirectory of a repository shares one folder; outside Git it is the directory itself. A Session in a scratch directory (`<product home>/scratch`, a Session without a folder) has no project.

A memory file:

```text
---
name: prefers-pnpm
description: Use pnpm, not npm, in every project
type: feedback
---

The user corrected `npm install` twice.
Why: the projects pin pnpm lockfiles.
How to apply: run pnpm for installs and scripts.
```

`name` is the file name: lowercase ASCII words joined by hyphens, at most 64 characters, and not `memory` (on a case-insensitive file system that is `MEMORY.md`). `description` is one line of at most 200 characters, `type` one of `user`, `feedback`, `project`, `reference`, and the body at most 20,000 characters. A file edited by hand lists with what its front matter holds: no description or no type when they are missing. A file whose name is not a memory name is ignored.

An index line is `- [name](name.md) [type] — description`, one per memory in name order, under `# Memory`.

Memory keeps no state in memory beyond a Session's resolved project folder and a process lock that runs writes one at a time, so an index always matches its folder.

## 3. Flows

### 3.1 Turning it on or off

The Settings page writes `enabled`. Each Session's `Memory` part reads the source when it mounts and on each change, and offers the tool while `enabled` is true; the change takes effect at the Session's next model request. The prompt sources read the source at each load: a Session that starts or resumes while it is off gets no memory guidance and no index, and one that resumes after it was turned off has both withdrawn.

### 3.2 A Session starts

`Memory` registers two prompt sources with the Session's prompt registry ([PromptSources](PromptSources.md)); the initial configuration delivers them with the others when the main branch opens, and again, compared with what the branch has, when it resumes.

| Source | Delivery | Order | Body |
| --- | --- | --- | --- |
| `lacus/memory/instructions` | System | 40 | The memory guide (§5.1); a member Session gets the reading guide |
| `lacus/memory/index` | State | 310 | `User memory:` and the user index, then `Project memory (<root>):` and the project index, each cut at 200 lines or 25,000 bytes with `… N more; list them with the memory tool.`; escaped as context text. No entry when both folders are empty |

The index of a running Session is not refreshed after a write: the model knows what it wrote, and the next Session or resume reads the new index.

### 3.3 A call

1. If the source is off, the call fails: memory is turned off in Settings.
2. A member Session's `write` or `delete` fails: only the leader writes memories.
3. The action runs:

| Action | Arguments | What happens | Result |
| --- | --- | --- | --- |
| `list` | `scope?` | — | Each scope's index (both without `scope`), `(none)` for an empty one |
| `read` | `scope`, `name` | — | The memory file as stored |
| `write` | `scope`, `name`, `description`, `type`, `content` | Masks secrets in the description and content (§6), writes the file (replacing one of the same name) and the folder's index | `Saved <scope> memory <name>.`, adding `Secrets in it were masked.` when masking changed it |
| `delete` | `scope`, `name` | Removes the file and writes the folder's index | `Deleted <scope> memory <name>.` |

`scope: "project"` in a Session without a project fails and says to use `user`.

### 3.4 The Settings page

The Web workspace's Memory page ([Web workspace §4.3](../web-workspace.md#43-settings-and-account-management-on-the-local-web-entry)) switches `enabled` through `settings.view` and `settings.edit`, lists the user's memories and those of one project, chosen among the workspaces and starting with the one of the Session last open, opens a memory to read or edit its description, type and content, deletes one, and clears all. Its writes go through `memory.write` without masking: the user saves what they typed.

## 4. Timing and conflicts

| Scenario | Outcome | Owner |
| --- | --- | --- |
| Two Sessions, or a Session and the Settings page, write at once | Writes run one at a time; the later write of a name wins, and the index matches the folder after each | Memory |
| A memory is deleted while a Session still lists it in its index | `read` fails with `No <scope> memory named <name>.`; the next Session's index no longer lists it | Memory |
| The user clears all while a Session runs | The folders are removed; later reads fail and later writes create them again | Memory |
| A file is edited by hand | The next index read lists it as its front matter says; `MEMORY.md` follows at the next write or delete in that folder | Memory |
| Git is missing or times out (5 s) resolving a project | The Session's directory is the project | Memory |
| The source is turned off while a call runs | The call finishes; the next request has no tool | Memory |

## 5. Context mapping

| The model sees | Form | Position |
| --- | --- | --- |
| The memory guide | Part of the System prompt, order 40 | Adopted with the System when the main branch opens |
| The indexes | `<lacus-state source="lacus/memory/index">` | Adopted state, after the Skill list |
| `memory` name, description and input schema | Tool declaration | Adopted `context/configured.tools` while the source is on |
| Lists, memory files, confirmations and errors | `ToolResult.content` text | Tool result position of the call |

### 5.1 Model-facing texts

| Text | Class |
| --- | --- |
| The guide: what memory is, the four types and what each holds, when to save, what not to save (what the repository records, what only matters now, secrets), checking the index before saving, deleting wrong memories, checking what a memory names before relying on it | Policy |
| The member guide: the index lists what earlier Sessions saved, read before relying on it, only the leader saves | Policy |
| The tool description, the schema's descriptions and the result and error sentences | Protocol |
| The index line format and the cut sentence | Protocol |
| Memory names, descriptions and bodies | Content written by the agent or the user, carried as material |

## 6. Secret masking

`secret_mask::mask_secrets` (App Server) and `maskSecrets` (`web/src/secret-mask.ts`) apply one rule to a text:

| Secret | Matched |
| --- | --- |
| API keys and tokens | `sk-…` (16+), `ghp_` `gho_` `ghu_` `ghs_` `ghr_` (20+), `github_pat_` (20+), `glpat-` (20+), `AKIA`/`ASIA` + 16, `xox[abposr]-` (10+), `AIza` + 35, a JWT (`eyJ….eyJ….…`), the token after `Bearer` (16+) |
| Passwords in URLs | The password of `scheme://user:password@` |
| Assignments | The value after `=`, `:` or `:=` of a name containing `password`, `passwd`, `secret`, `token`, `api_key`, `access_key`, `private_key` or `credential`: quoted, when it has a digit and 6+ characters or has 12+; unquoted, when it has a letter, a digit and 6+ characters and no `.`. A value starting with `$`, `%`, `/`, `~`, `.` or `@` is a reference or a path and stays |
| Private keys | The body between `-----BEGIN … PRIVATE KEY-----` and its `END` line, or the end of the text |

Overlapping matches merge. A secret of at least 16 non-whitespace characters keeps its first 8; every other non-whitespace character becomes `*`, so line breaks and lengths stay. `secret_mask::hide_secrets`, for text sent off the computer ([Notifications](Notifications.md)), finds the same secrets plus any assigned value of 4 or more characters, and replaces each with `******` whole. Word boundaries are ASCII, so a key right after Chinese text is found. The rule masks for display and storage; it is not a guarantee that no secret remains.

Uses:

- Memory masks a model's `write` before saving (§3.3).
- The Web workspace masks user messages, replies, thinking, tool inputs and outputs, error rows and the rail's message previews while the browser preference "Hide secrets in messages" (Appearance, on by default) is on ([Web workspace §4.8](../web-workspace.md#48-transcript-views-and-the-desktop-host)). Markdown is masked with a stand-in character that becomes `*` once parsed, so a mask never reads as emphasis. Copy actions copy the original text.
- Other outputs that leave the conversation, such as pushed summaries, call `mask_secrets`.

## 7. Interfaces

| Interface | Kind | Purpose |
| --- | --- | --- |
| `memory` | Tool in the `memory` tool source (Session), risk `session` | `{action: "list" \| "read" \| "write" \| "delete", scope?: "user" \| "project", name?, description?, type?: "user" \| "feedback" \| "project" \| "reference", content?}`; a member's schema offers `list` and `read` only |
| `lacus/memory/instructions`, `lacus/memory/index` | Prompt sources (Session) | §3.2 |
| `memory` | Settings source, user file `memory.json` | §2 |
| `memory.list` | Management method, read | `{cwd?}` → `{user: [{name, description, type?}], project?: {root, entries}}`; `project` is absent without `cwd` or when `cwd` has no project |
| `memory.read` | Management method, read | `{scope, cwd?, name}` → `{name, description, type?, content}` |
| `memory.write` | Management method, write | `{scope, cwd?, name, description, type, content}` → the saved memory |
| `memory.delete` | Management method, write | `{scope, cwd?, name}` → `{}` |
| `memory.clear` | Management method, write | `{}` → `{}`: removes every folder |

`cwd` names the project of `scope: "project"`. Argument errors, a missing memory and a store that cannot be written are `ToolResult`s with `isError: true`, or `invalid_params` errors of the methods, with a sentence that says what to change.

## 8. Security

- The store is owner-only (directories `0700`, files `0600`) and lives under the product home; it is never uploaded.
- The tool reads and writes only the store: a memory is addressed by scope and name, and a name has no path separator.
- The tool has risk `session`, so no preset asks for approval: it writes only the agent's own notes. A member Session gets `list` and `read` only, so a delegated task cannot change what later Sessions read.
- A model's write masks secrets before saving (§6), and the guide tells the model not to save them.
- Memories are context the user did not type in this Session. The index is escaped as context text, and the guide tells the model to check what a memory names before relying on it.
- `enabled` is user-only. The user lists, edits, deletes and clears memories in Settings.

## 9. Rule check

None of the parts is a Capability: none injects `dispatcher` or `timeline` ([plugin contract §6](../plugin-contract.md#6-capability)).

| Rule | How this document complies |
| --- | --- |
| Principles §4 rule 1 (commands for others' state) | Memory changes no other module's state: prompt entries are adopted by Prompt, tool results written by ToolExecutor, and `memory.json` through the Settings service as the source's owner. |
| Principles §4 rule 2 (handover) | Not applicable: Memory takes over no object; it answers the loads Prompt asks for and runs the calls ToolExecutor hands it. |
| Principles §4 rule 3 (before callbacks only) | No intervention before a write; argument checks are inside the tool handler and the methods. |
| Principles §4 rule 4 (no business meaning in core) | No core change; Memory uses prompt source registration, tool registration and declared Settings sources. |
| Principles §4 rule 5 (batch) | Not applicable: Memory decides from call arguments, files and its source, not from events. |
| Principles §4 rule 6 (context from handed-over events) | The indexes reach the model as prompt entries Prompt adopts, and results as `step/tool-result` facts ToolExecutor writes. |
| Principles §4 rule 7 (public events and services only) | Memory uses `settings`, `managementMethods`, `partRegistry`, `toolRegistry`, `promptRegistry`, `sessionConfig` and the `SettingsChanged` event. |
| Principles §4 rule 8 (requirements to mechanism owners) | None raised (§10). |
| Principles §4 rule 9 (only facts later decisions use) | Memory writes no event. The files are business data outside the Timeline, like `AGENTS.md`; what a branch read of them is its adopted prompt entries. |
| Principles §1 (Capability and App Server boundary) | Not a Capability. A built-in App Server row (`memory`) with a Session part, like Computer's; it adds no host port. |
| ADR 002 D1 (scope follows state) | The source, the store and the methods belong to the process row; the prompt sources, the tool and the resolved project to the Session. |
| ADR 002 D2 (no wiring modules) | No wiring module. |
| ADR 002 D3 (dependencies follow scope) | Settings, management methods and the part registry are process services; `toolRegistry`, `promptRegistry` and `sessionConfig` belong to the Session. |
| ADR 002 D4 (structural vs business configuration) | PluginManager owns the row's on/off state; `memory.json` is business configuration read when a Session mounts, on each change, at each prompt load and at each call. |
| ADR 002 D5 (language-neutral contracts) | The tool, its results, the prompt sources, the source, the methods and the file format are neutral; the Rust form is the implementation. |

## 10. Requirements raised to mechanism owners

None. Prompt sources, tool sources, declared Settings sources with user-only members and management methods already have contracts and implementations.
