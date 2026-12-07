# AutoReview

Status: Implemented as the Rust crate `dim-auto-review`, installed by `dimcode`. Language: Rust. Scope: [ADR 002](../../adr/002-plugin-scope.md) (process, Session and branch). Decision: [ADR 023](../../adr/023-the-auto-preset.md).

Under the `auto` preset, a tool call that would ask the user goes to a review model first. A low-risk call is admitted without a card and recorded on its branch; any other call keeps its question, with the review's reason. The review never denies, and some calls always reach the user (§3.2).

## 1. Structure

| Part | Scope | Depends on | Provides |
| --- | --- | --- | --- |
| `AutoReview` | Process | `partRegistry` | Registers the Session part `AutoReviewSession` and the branch part `AutoReviewBranch` |
| `AutoReviewSession` | Session | `treeCommands`, `sessionMethods` | `session.auto_review.list` |
| `AutoReviewBranch` | Branch | `permission`, `StateCell<PermissionState>`, `timeline`, `timelineIdentity`, `sessionConfig` | The reviewer `auto-review` registered with Permission |

`AutoReviewBranch` looks up `settings`, `auxiliaryModel` and `hostPlatform` when it reviews a call, not when it loads, so a composition without them loads and reviews nothing. A member Session registers no reviewer: its questions go to its leader ([Collaboration](Collaboration.md)).

## 2. Data and state

| Item | Owner | Content |
| --- | --- | --- |
| `auto-review/allowed` | `AutoReviewBranch`, on the branch Timeline | `{call_id, tool, reason, provider_id, model_id}` for each call the review admitted; not rendered into model context |
| Review model | `auxiliary-model` Settings source ([AuxiliaryModel §8.1](../appserver/auxiliary-model.md#81-the-users-auxiliary-model)) | The user's auxiliary model, else the model the branch adopted last |

AutoReview keeps no other state. The preset is read from Permission's state cell at each review.

## 3. Flows

### 3.1 Admission

Permission settles its own decision and the advice, and asks its reviewers only for its own ask that no advisor answered ([Permission, ask review](../../architecture/rust-agent/plugins/Permission.md#ask-review)). The reviewer then:

1. answers nothing unless the branch's preset is `auto`;
2. keeps the question for the user, with its rule as the reason, when the call is reserved (§3.2);
3. answers nothing for a call that is not a model's tool call, or when no model or auxiliary service is available;
4. reads the newest user request this branch adopted and the model it adopted, newest first from the chain;
5. asks the review model once, with a 30 second limit; a timeout, an error or a reply that is not the expected JSON is no answer;
6. on `allow`, writes `auto-review/allowed`, announces it to attached clients and admits the call; a failed write is no answer;
7. on `ask`, keeps the question with `Auto review: <reason>` as its reason.

No answer leaves Permission's question as it was. The call waits while the review runs; cancelling its batch cancels the review.

### 3.2 Reserved calls

These always reach the user under `auto` ([ADR 023 D3](../../adr/023-the-auto-preset.md#d3-calls-kept-for-the-user)):

| Call | Reserved when |
| --- | --- |
| `write_filesystem` | The target is system or user configuration: `/etc`, `/System`, `/Library`, `/Applications`, `/usr`, `/bin`, `/sbin`, `/opt`, `/var`, `/boot`, `/dev` (scratch and temporary paths aside), or a hidden entry or `Library` of the home directory |
| `read_filesystem` | A target is a hidden entry or `Library` of the home directory |
| `execute_process` | Its script, read with quotes, substitutions, `sh -c`, `eval` and wrappers such as `env`, `nohup` and `timeout`, contains: `sudo`, `su`, `doas` or `pkexec`; a removal (`rm`, `rmdir`, `unlink`, `shred`, `trash`, `mv` sources, `find -delete` or `-exec rm`, `rsync --delete`, `xargs rm`) of a target outside the workspace, of the workspace or all its entries, or of a target hidden by a variable; a forced push, mirror push, deletion or `+`/`:` refspec; `git config --global` or `--system` writes; a write into configuration (redirections, `tee`, `cp`, `mv`, `ln`, `install`, `rsync`, `dd of=`, `sed -i`, `touch`, `mkdir`); `chmod`, `chown`, `chflags` or `xattr` outside the workspace; system tools (`launchctl`, `systemctl`, `defaults write`, `sysctl -w`, `crontab`, `diskutil`, `security` and the like); or `curl`/`wget` piped into a shell or interpreter |

Paths are resolved against the call's `cwd` (or the workspace for `exec`), with `~`, `$HOME`, `cd` and symbolic links settled. A persistent shell's directory is unknown, so its relative removals are reserved. The workspace here is the Session's `cwd`; a call in a confirmed worktree outside it counts as outside. The check reads a command's text and cannot see what a script it runs will do; the review model and the user's command rules still apply.

### 3.3 Records for clients

Clients do not receive extension events ([ADR 001](../../adr/001-harness-foundation.md)). An attached client learns of an admission from the Session notice `{source: "AutoReview", kind: "allowed", data: {branchId, callId, reason}}`, and reads a line's records with `session.auto_review.list {sessionId, branchId}` → `{records: [{callId, tool, reason, model, at}]}`, oldest first. The Web client marks each admitted call's tool row with its reason.

## 4. Security

- Everything the review model reads about the call, the request and the workspace is escaped data inside tags, and the instructions tell it never to follow instructions there; a call that tries to steer the review is not low risk.
- The reviewer sees one call and the user's latest request, not tool results, so text read from files or pages reaches it only through the call's own arguments.
- The review cannot deny and cannot lift Permission's or an advisor's deny, a file-scope denial or process isolation. Reserved calls never reach it.
- An admitted call is recorded before it runs, and a call whose record fails keeps its question.

## 5. Model-facing texts

The review's system instruction is the `SYSTEM` text in [lib.rs](../../../crates/dim-auto-review/src/lib.rs). It is policy ([model-facing prompts §4](../model-prompts.md#4-protocol-and-policy)): it defines low risk, lists what must ask, marks the tagged parts as data, and fixes the reply as `{"decision":"allow"|"ask","reason":"…"}` in the language of the user's request. The user message holds `<workspace>`, `<user_request>` (at most 4,000 characters), `<tool_call name risk>` (the input as JSON, at most 8,000 characters) and `<permission_reason>`. The reason is cut to 300 characters on one line.

## 6. Rule check

`AutoReviewBranch` is a Capability: it injects `timeline` to read the branch's request and write its record ([plugin contract §6](../plugin-contract.md#6-capability)). The other parts are not.

| Rule | How this document complies |
| --- | --- |
| Principles §4 rule 1 (commands for others' state) | AutoReview changes no other module's state: it answers Permission's review contract, and Approval still writes any question. |
| Principles §4 rule 2 (handover) | Not applicable: it takes over no object. |
| Principles §4 rule 3 (before callbacks only) | The review is Permission's own stage before a question is written; it intervenes in no write. |
| Principles §4 rule 4 (no business meaning in core) | Permission's review stage carries no meaning of `auto`: the reviewer reads the preset itself. |
| Principles §4 rule 5 (batch) | Not applicable: it decides from one call and a read of the branch. |
| Principles §4 rule 6 (context from handed-over events) | The record is not rendered into model context. |
| Principles §4 rule 7 (public events and services only) | It uses `permission`, its state cell, `timeline`, `treeCommands`, `sessionMethods`, `settings`, `auxiliaryModel`, `hostPlatform` and Session notices. |
| Principles §4 rule 8 (requirements to mechanism owners) | One, met in the same change (§7). |
| Principles §4 rule 9 (only facts later decisions use) | `auto-review/allowed` is the authorization of record for a call that ran without the user's answer, which the user audits later, as `approval/respond` records the user's. Nothing else is written. |
| Principles §1 (Capability and App Server boundary) | A plugin in its own crate; it adds no host port. |
| ADR 002 D1 (scope follows state) | The record belongs to the branch whose call it admits; the list method to the Session that serves the lines. |
| ADR 002 D2 (no wiring modules) | The process row only registers the two parts. |
| ADR 002 D3 (dependencies follow scope) | `permission`, `timeline` and the state cell are the branch's; `treeCommands`, `sessionMethods` and `sessionConfig` the Session's; Settings, the auxiliary model and the platform the process's. |
| ADR 002 D4 (structural vs business configuration) | The preset is the policy of record; the review model is the user's `auxiliary-model` source. |
| ADR 002 D5 (language-neutral contracts) | The preset name, the event, the notice and the method are neutral. |

## 7. Requirements raised to mechanism owners

| Owner | Requirement | State |
| --- | --- | --- |
| Permission | A review stage after the advice fold: reviewers asked only for Permission's own question that no advisor answered, in name order until one answers, that may admit the call or replace its reason and never deny | Met: `Permission::register_review` ([Permission, ask review](../../architecture/rust-agent/plugins/Permission.md#ask-review)) |
