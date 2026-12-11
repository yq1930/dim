# AutoReview

Status: Implemented as the Rust crate `dim-auto-review`, installed by `dimcode`. Language: Rust. Scope: [ADR 002](../../adr/002-plugin-scope.md) (process, Session and branch). Decision: [ADR 023](../../adr/023-the-auto-preset.md).

Under the `auto` preset, a tool call that would ask the user goes to a review model first. A low-risk call is admitted without a card, and any other call a model made is blocked: it fails with the review's reason, which the model reads. Both are recorded on the branch. Some calls are never run on a review (§3.2). The user is asked only when the review gives no answer, for a call no model made, or once blocks pile up (§3.1). While a branch is in `auto`, its model is told so, and to carry routine choices through instead of stopping to ask (§3.4).

## 1. Structure

| Part | Scope | Depends on | Provides |
| --- | --- | --- | --- |
| `AutoReview` | Process | `partRegistry` | Registers the Session part `AutoReviewSession` and the branch part `AutoReviewBranch` |
| `AutoReviewSession` | Session | `treeCommands`, `sessionMethods` | `session.auto_review.list` |
| `AutoReviewBranch` | Branch | `permission`, `StateCell<PermissionState>`, `timeline`, `timelineIdentity`, `branchLifecycle`, `sessionConfig`, `treeCommands` | The reviewer `auto-review` registered with Permission, and the mode note in the branch's context |

`AutoReviewBranch` looks up `settings`, `auxiliaryModel` and `hostPlatform` when it reviews a call, not when it loads, so a composition without them loads and reviews nothing. A member Session registers no reviewer: its questions go to its leader ([Collaboration](Collaboration.md)).

## 2. Data and state

| Item | Owner | Content |
| --- | --- | --- |
| `auto-review/allowed` | `AutoReviewBranch`, on the branch Timeline | `{call_id, tool, reason, provider_id, model_id}` for each call the review admitted; not rendered into model context |
| `auto-review/blocked` | `AutoReviewBranch`, on the branch Timeline | The same fields for each call it blocked, with null model fields when a rule of §3.2 blocked it; not rendered into model context |
| `auto:mode` block | `AutoReviewBranch`, an `input/message` block on the branch Timeline | `<dim-auto status="on">` with the mode note when the branch enters `auto`, `<dim-auto status="off">` retired when it leaves (§3.4); rendered into model context |
| Block counts | `AutoReviewBranch`, in memory | Blocks in a row and in all on the branch, for the fallback of §3.1; they start over when the part loads |
| Review model | `auxiliary-model` Settings source ([AuxiliaryModel §8.1](../appserver/auxiliary-model.md#81-the-users-auxiliary-model)) | The user's auxiliary model, else the model the branch adopted last |

AutoReview keeps no other state. The preset is read from Permission's state cell at each review.

## 3. Flows

### 3.1 Admission

Permission settles its own decision and the advice, and asks its reviewers only for its own ask that no advisor answered ([Permission, ask review](../../architecture/rust-agent/plugins/Permission.md#ask-review)). The reviewer then:

1. answers nothing unless the branch's preset is `auto`;
2. for a call that is not a model's tool call, keeps the question for the user, with `Auto mode: <rule>` as the reason, when the call is reserved (§3.2), and otherwise answers nothing;
3. blocks a reserved call with its rule as the reason;
4. answers nothing when no model or auxiliary service is available;
5. reads the newest user request this branch adopted and the model it adopted, newest first from the chain;
6. asks the review model once, with a 30 second limit; a timeout, an error or a reply that is not the expected JSON is no answer;
7. on `allow`, writes `auto-review/allowed`, announces it to attached clients, ends a run of blocks and admits the call; a failed write is no answer;
8. on `block` (or `deny`, or an older `ask`), blocks the call with the review's reason.

A block writes `auto-review/blocked`, announces it and denies the call with `Auto mode blocked this call. Reason: <reason>` and a line telling the model to find another way within the user's request or to tell the user what it needs; a failed write does not lift the block. Blocks fall back to the user ([ADR 023 D6](../../adr/023-the-auto-preset.md#d6-repeated-blocks-ask-the-user)): after three in a row, the next call that would be blocked keeps its question instead, with `Auto review: <reason>` or `Auto mode: <rule>` as the reason, and the run starts over; after twenty on the branch every such call keeps its question.

No answer leaves Permission's question as it was. The call waits while the review runs; cancelling its batch cancels the review.

### 3.2 Reserved calls

These never run on a review under `auto`: a model's call is blocked and any other asks ([ADR 023 D3](../../adr/023-the-auto-preset.md#d3-calls-never-run-on-a-review)):

| Call | Reserved when |
| --- | --- |
| `write_filesystem` | The target is system or user configuration: `/etc`, `/System`, `/Library`, `/Applications`, `/usr`, `/bin`, `/sbin`, `/opt`, `/var`, `/boot`, `/dev` (scratch and temporary paths aside), or a hidden entry or `Library` of the home directory |
| `read_filesystem` | A target is a hidden entry or `Library` of the home directory |
| `execute_process` | Its script, read with quotes, substitutions, `sh -c`, `eval` and wrappers such as `env`, `nohup` and `timeout`, contains: `sudo`, `su`, `doas` or `pkexec`; a removal (`rm`, `rmdir`, `unlink`, `shred`, `trash`, `mv` sources, `find -delete` or `-exec rm`, `rsync --delete`, `xargs rm`) of a target outside the workspace, of the workspace or all its entries, or of a target hidden by a variable; a forced push, mirror push, deletion or `+`/`:` refspec; `git config --global` or `--system` writes; a write into configuration (redirections, `tee`, `cp`, `mv`, `ln`, `install`, `rsync`, `dd of=`, `sed -i`, `touch`, `mkdir`); `chmod`, `chown`, `chflags` or `xattr` outside the workspace; system tools (`launchctl`, `systemctl`, `defaults write`, `sysctl -w`, `crontab`, `diskutil`, `security` and the like); or `curl`/`wget` piped into a shell or interpreter |

Paths are resolved against the call's `cwd` (or the workspace for `exec`), with `~`, `$HOME`, `cd` and symbolic links settled. A persistent shell's directory is unknown, so its relative removals are reserved. The workspace here is the Session's `cwd`; a call in a confirmed worktree outside it counts as outside. The check reads a command's text and cannot see what a script it runs will do; the review model and the user's command rules still apply.

### 3.4 Telling the model

Without a word about the mode the model would still stop to ask the user before routine choices, which the reviewer never sees. So, as Claude Code's auto mode reminds its model, `AutoReviewBranch` keeps the mode in the branch's context once the branch is active. It watches Permission's state cell, and when the preset becomes `auto` it writes an input of one block keyed `auto:mode`: `<dim-auto status="on">` with the note of §5. The key keeps the block in effect, and compaction replays it, as Planning's `plan:mode` block is kept ([Planning](Planning.md)). When the preset leaves `auto`, including for plan mode's `read-only`, it writes `<dim-auto status="off">`, which supersedes the on block where the model reads on and retires the key, so compaction replays neither; plan mode's restore of `auto` writes the on block again.

The block is the only state: when the part loads it reads the newest `auto:mode` block of the branch's chain, its ancestors' included, so a reload, a fork or a branch whose parent was in `auto` writes nothing until the mode changes. The input carries only blocks, so it wakes no idle branch: the model reads it with its next step, the next message's or the current turn's. A failed write is logged and tried again at the next change. A member Session's branch writes none, as it registers no reviewer.

### 3.5 Records for clients

Clients do not receive extension events ([ADR 001](../../adr/001-harness-foundation.md)). An attached client learns of an admission or a block from the Session notice `{source: "AutoReview", kind: "allowed" | "blocked", data: {branchId, callId, reason}}`, and reads a line's records with `session.auto_review.list {sessionId, branchId}` → `{records: [{callId, tool, decision: "allowed" | "blocked", reason, model, at}]}`, oldest first. The Web client marks each admitted or blocked call's tool row with its reason.

## 4. Security

- Everything the review model reads about the call, the request and the workspace is escaped data inside tags, and the instructions tell it never to follow instructions there; a call that tries to steer the review is not low risk.
- The reviewer sees one call and the user's latest request, not tool results, so text read from files or pages reaches it only through the call's own arguments.
- The review can only admit or block what Permission would ask about: it cannot lift Permission's or an advisor's deny, a file-scope denial or process isolation. Reserved calls never reach it.
- A block never runs a call; only a call no model made, a review without an answer and the fallback after repeated blocks reach the user.
- An admitted call is recorded before it runs, and a call whose record fails keeps its question.

## 5. Model-facing texts

The review's system instruction is the `SYSTEM` text in [lib.rs](../../../crates/dim-auto-review/src/lib.rs). It is policy ([model-facing prompts §4](../model-prompts.md#4-protocol-and-policy)): it defines low risk with examples close to Claude Code's auto mode defaults (workspace work, declared dependencies, read-only requests, a plain push of a non-default branch), lists what is blocked, marks the tagged parts as data, and fixes the reply as `{"decision":"allow"|"block","reason":"…"}` in the language of the user's request. The user message holds `<workspace>`, `<user_request>` (at most 4,000 characters), `<tool_call name risk>` (the input as JSON, at most 8,000 characters) and `<permission_reason>`. The reason is cut to 300 characters on one line.

The main model's mode note is `MODE_ON` in the same file: auto mode is on and the user chose to be interrupted rarely; carry the work through without confirming routine choices, deciding what the request, the code or a sensible default settles and naming the assumption in the reply; ask only for a decision that is the user's and changes the outcome, or when it cannot go on; calls are reviewed instead of asked about, and a blocked call fails with its reason; and auto mode is no license to destroy, so deleting data, irreversible changes and actions on shared or production systems still need the user's explicit request. `MODE_OFF` says that calls needing approval ask the user again. Both are policy, wrapped in `<dim-auto status="…">`.

## 6. Rule check

`AutoReviewBranch` is a Capability: it injects `timeline` to read the branch's request and write its records, and `treeCommands` to write the mode note ([plugin contract §6](../plugin-contract.md#6-capability)). The other parts are not.

| Rule | How this document complies |
| --- | --- |
| Principles §4 rule 1 (commands for others' state) | AutoReview changes no other module's state: it answers Permission's review contract, and Approval still writes any question. |
| Principles §4 rule 2 (handover) | Not applicable: it takes over no object. |
| Principles §4 rule 3 (before callbacks only) | The review is Permission's own stage before a question is written; it intervenes in no write. |
| Principles §4 rule 4 (no business meaning in core) | Permission's review stage carries no meaning of `auto`: the reviewer reads the preset itself. |
| Principles §4 rule 5 (batch) | Not applicable: it decides from one call and a read of the branch. |
| Principles §4 rule 6 (context from handed-over events) | The records are not rendered into model context; a blocked call's reason reaches the model as that call's failure. The mode note reaches it as a keyed input block written through `treeCommands`, as Planning's mode reaches it. |
| Principles §4 rule 7 (public events and services only) | It uses `permission`, its state cell, `timeline`, `treeCommands`, `branchLifecycle`, `sessionMethods`, `settings`, `auxiliaryModel`, `hostPlatform` and Session notices. |
| Principles §4 rule 8 (requirements to mechanism owners) | One, met in the same change (§7). |
| Principles §4 rule 9 (only facts later decisions use) | `auto-review/allowed` is the authorization of record for a call that ran without the user's answer, which the user audits later, as `approval/respond` records the user's; `auto-review/blocked` is the record of a call refused without the user, audited the same way; the `auto:mode` block is what the model reads of the mode, and the fact a reload reads back. Nothing else is written. |
| Principles §1 (Capability and App Server boundary) | A plugin in its own crate; it adds no host port. |
| ADR 002 D1 (scope follows state) | A record and the block counts belong to the branch whose call is reviewed; the list method to the Session that serves the lines. |
| ADR 002 D2 (no wiring modules) | The process row only registers the two parts. |
| ADR 002 D3 (dependencies follow scope) | `permission`, `timeline`, `branchLifecycle` and the state cell are the branch's; `treeCommands`, `sessionMethods` and `sessionConfig` the Session's; Settings, the auxiliary model and the platform the process's. |
| ADR 002 D4 (structural vs business configuration) | The preset is the policy of record; the review model is the user's `auxiliary-model` source. |
| ADR 002 D5 (language-neutral contracts) | The preset name, the event, the notice and the method are neutral. |

## 7. Requirements raised to mechanism owners

| Owner | Requirement | State |
| --- | --- | --- |
| Permission | A review stage after the advice fold: reviewers asked only for Permission's own question that no advisor answered, in name order until one answers, that may admit the call, block it as a deny or replace its reason | Met: `Permission::register_review` ([Permission, ask review](../../architecture/rust-agent/plugins/Permission.md#ask-review)) |
