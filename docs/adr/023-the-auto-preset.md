# 023: The auto preset

Decision status: Proposed.

## Context

[ADR 022](022-the-ask-preset.md) leaves four presets. `workspace-write` asks for every command and
other non-file call, and `full-access` asks for nothing. Users want a mode between them, as coding
agents now offer: routine calls run without a card, and risky ones still reach the user. Claude
Code's auto mode reviews such calls with a model before they run.

A plugin can already advise on an admission ([Hooks A.6.1](../design/plugins/Hooks.md#a61-tool-advice-in-permission)),
but advice is asked beside the other advisors and cannot see them. A review that runs beside them
would re-ask calls another advisor already allowed (an allowed computer-use app, a hook's allow)
and record approvals that a later advisor overturns.

## Decision

### D1. A fifth preset, `auto`

`auto` keeps the `workspace-write` boundary and decisions: the same file facts, the same denials
and the same questions. A question that would reach the user is first put to the reviewers
registered with the branch's Permission (D2). Without a reviewer `auto` decides as
`workspace-write`. The [AutoReview](../design/plugins/AutoReview.md) plugin is the reviewer that
answers under `auto`.

### D2. Review after the advice, never a deny

Permission asks its reviewers after it folds the advice, and only for its own ask that no advisor
answered. A call Permission or an advisor allowed or denied is not reviewed, and neither is an
advisor's ask, such as a hook's or computer use's question about a new app: it is that advisor's
question for the user. Reviewers are asked in name order
until one answers. A reviewer admits the call or leaves the ask to the user with its own reason;
it cannot deny. An error, a withdrawal or no answer leaves the ask as it was.

### D3. Calls kept for the user

Under `auto` some calls always reach the user, whatever a model would say: deleting outside the
workspace or the workspace itself, force pushes and remote branch deletions, running as another
user, changing system or user configuration, running code piped from the network, and reading
configuration or credential files in the home directory. AutoReview's design keeps the list; it may
grow stricter, never looser.

### D4. Every admitted call is recorded

A call the review admits writes `auto-review/allowed` on its branch before it runs, with the call
id, tool, reason and model. It is the authorization of record for that call, as
`approval/respond` is for the user's answer. A call whose record cannot be written keeps its ask.

### D5. Rank, name and surfaces

The presets rank `read-only < ask < workspace-write < auto < full-access`; caps, containment and
the Scheduler and Workflow bounds compare in that order. The protocol name is `auto`. Every surface
that lists the presets lists five: the CLI `--permission` flag and `/permissions`, ACP modes, hook
payloads' `permission_mode`, the Scheduler and Workflow schemas and the plugin types. Clients
present `auto` as Auto and `full-access` as Full access.

## Consequences

- ADR 018 D1 lists five presets and ADR 022 D2's rank gains `auto`. Their other decisions are
  unchanged.
- A record or request naming `auto` cannot be read by a build from before this decision, whose
  preset parsing is strict. In the current alpha that is accepted rather than migrated.
- A review costs one model call per question and holds the call until it answers, for at most the
  reviewer's timeout.
- Plan mode is unchanged: it switches to `read-only` and restores the preset it replaced, `auto`
  included.
