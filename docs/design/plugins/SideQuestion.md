# SideQuestion

Status: Implemented as a built-in Rust part in `lacus-agent-capabilities`. Language: Rust. Scope: [ADR 002](../../adr/002-plugin-scope.md) (Session).

SideQuestion serves `/btw`: the user asks a quick question beside the work, and gets an answer without stopping or steering the turn. The answer goes back to the caller only. It enters no Timeline event, no storage and no model context, so the next real request is the same with or without it.

## 1. Structure

| Part | Scope | Depends on | Provides |
| --- | --- | --- | --- |
| `SideQuestion` | Session | `S:SessionMethods`, `S:TreeCommands`, `P:ModelHost`, `P:ProviderConnectionResolver` | `session.btw` with `sessionMethods` |

The product root installs it beside PromptSuggestion ([`crates/lacus-app-server/src/cli.rs`](../../../crates/lacus-app-server/src/cli.rs)), where the model is the process one. It owns no state.

## 2. Flow

`session.btw.ask {sessionId, text}`:

1. Reads the main line's newest `model/call` through ContextPreparation, and folds that request's output events (`step/text`, the tool call events, and `step/model-content` when the provider's content is kept) into the reply so far. Before the first model request there is nothing to ask about, and the call fails with `no_conversation`.
2. Builds the side request: the call's request as that call sent it (images adapted to the model, `metadata.session_id` stamped), then the text that request's reply holds so far as one assistant message, then one user message with the question and the instruction. Tool calls and thinking are left out, so the request never holds a call without its result. Provider, model, system, tools and configuration are the call's own, so the provider reads the cached prefix.
3. Resolves the connection and invokes the model. The text of the reply is the answer; a tool call ends the reading.
4. Replies `{text}`.

The question holds 1 to 4,000 characters. The call fails with `timeout` after 120 seconds, with `no_answer` when the reply has no text, and with `cancelled` when the caller cancels or the part unloads.

## 3. Context mapping

| The model sees | Form | Position |
| --- | --- | --- |
| The question, and the instruction to answer briefly from the conversation, call no tools and not continue the task | User message text | After the reply so far, in the side request only |

The instruction is protocol text ([model prompts §4](../model-prompts.md#4-protocol-and-policy)). The main line never sees the question or the answer.

## 4. Rule check

| Rule | How this document complies |
| --- | --- |
| Principles §4 rule 1 (commands for others' state) | Changes no other module's state; reads the Timeline through ContextPreparation. |
| Principles §4 rule 9 (only facts later decisions use) | Writes no event: the answer is display-only. |
| ADR 002 D1 (scope follows state) | Session scope: it reads one Session's main line. |
| ADR 002 D3 (dependencies follow scope) | Session services plus the process model host and resolver, as PromptSuggestion. |
