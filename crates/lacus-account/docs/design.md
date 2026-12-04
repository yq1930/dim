# LacusAccount design

Status: implemented. The Lacus account (`lacus-account`) as a Rust process plugin of the App Server: sign-in with an emailed code on the Lacus account service's login page, the account's identity, plan and credits, and usage reports, the token count of each model call made while signed in. It binds the same managed provider seam as the Dim account ([DimOAuth design](../../dim-oauth/docs/design.md)); a process binds one of the two.

## 1. Structure

```text
dim-app-server process tree (`dimcode` built with LACUS_ACCOUNT_URL, product home set)

  FileStorage  ──▶ LacusAccount ──provides──▶ Arc<dyn ManagedProvider>
  partRegistry ──▶    │   ▲                          │
                      │   │ new calls  ManagedProviders ◀── ManagedProviderBinding
                      │   │                 │
                      │  LacusUsage         ├── account.* RPC (management)
                      │  (every branch)     └── Provider service: empty catalog
                      │ HTTP(S)
                      ▼
          Lacus account service
          (login page, email codes, accounts,
           plans, usage totals)
```

| Part | Owns |
| --- | --- |
| `LacusAccount` (this crate, process) | Device login attempts and their polling, the `lacusAccount` record of `auth.json`, access-token refresh under the file lease, usage requests, the usage reporter and its outbox `lacus-usage.json`; its accepted work |
| `LacusUsage` (this crate, branch) | Handing the branch's new `model/usage` facts to the reporter |
| Lacus account service (a separate deployment) | The login page, the sending mailbox and the codes it emails, accounts, sessions, plans, credits and usage totals |
| `ManagedProvider`, `ManagedProviderBinding`, `ManagedProviders` | As for the Dim account ([DimOAuth design §1](../../dim-oauth/docs/design.md#1-structure)) |

### 1.1 Sign-in

```text
client          LacusAccount                 account service            login page
  │ account.login.begin │                           │                      │
  │────────────────────▶│ POST /v1/device/authorize │                      │
  │                     │──────────────────────────▶│                      │
  │                     │◀──────────────────────────│                      │
  │◀────────────────────│ attempt, verificationUri(Complete), userCode     │
  │ shows the page's URL│ POST /v1/device/token every `interval` s         │
  │                     │──────────────────────────▶│ authorization_pending│
  │                     │       user opens the page │◀─── email address ───│
  │                     │      and reads their mail │◀─── emailed code ────│
  │                     │──────────────────────────▶│                      │
  │                     │◀── tokens and account ────│                      │
  │ account.login.status: completed (new credential epoch)                 │
```

`verificationUri` is the service's login page and `verificationUriComplete` the same page for this attempt (`…/login?code=BCDF-GHJK`), which clients draw as a QR code and offer as a link. The page shows the attempt's user code for the user to compare with the client's, takes an email address, and authorizes the attempt once the user enters the six-digit code sent to that address. The login methods are `["device"]`; the browser methods reject their input. `slow_down` adds two seconds to the interval; `expired_token` expires the attempt; any other rejection fails it with `lacus_device_error`, and a record that cannot be written with `lacus_store_error`. Unreachable service, 5xx and 429 replies keep polling until the attempt's deadline. Cancellation, sign-out and unload cancel pending attempts.

### 1.2 Record

The `lacusAccount` field of `auth.json`, written with mode 0600 under the file's lease; the other root fields belong to their owners and are kept:

```json
{
  "lacusAccount": {
    "schemaVersion": 1,
    "credentialEpoch": "uuid",
    "generation": 2,
    "session": {
      "issuer": "https://account.example.com",
      "subject": "u_…",
      "name": "…",
      "accessToken": "lat_…",
      "refreshToken": "lrt_…",
      "accessExpiresAt": 1764662400000
    }
  }
}
```

A sign-in starts a new credential epoch and increments the generation; a sign-out removes the session and increments the generation. A missing or unreadable record, an unknown schema version and a session whose `issuer` is not this build's service are signed out. An access token within a minute of its expiry is refreshed under the lease before use, so two processes never rotate the same refresh token.

### 1.3 Service contract

Paths are relative to `LACUS_ACCOUNT_URL`; bodies are JSON with camelCase fields.

| Call | Request | Reply |
| --- | --- | --- |
| `POST v1/device/authorize` | `{}` | `deviceCode`, `userCode`, `verificationUri`, `verificationUriComplete`, `expiresIn` (s, at most 3600), `interval` (s) |
| `POST v1/device/token` | `deviceCode` | 400 `error`: `authorization_pending`, `slow_down`, `expired_token` or `invalid_grant`; 200 `accessToken`, `refreshToken`, `expiresIn`, `account: {subject, name}` |
| `POST v1/token/refresh` | `refreshToken` | 200 as above, rotating the refresh token; 401 when the session is gone |
| `GET v1/usage` | bearer access token | the [usage DTO](../../dim-app-server/README.md#managed-provider-plugins): `plan`, `credits`, `windows`, `features`; the free plan's `windows` are the last 5 hours and the last 7 days, without `tokenCap`; 401 when the token is rejected |
| `POST v1/usage/report` | bearer access token; `events`: at most 200 calls `{id, at, tokens}` (§1.4) | 204; 400 for a batch it will never take; 401 when the token is rejected |
| `POST v1/logout` | bearer access token | 2xx, or 401 for a session already gone |

### 1.4 Usage reports

Models run on the user's own provider keys, so only the client sees the tokens they use. The client reports each model call's count and the service adds them up per account, for the account page's last 5 hours and last 7 days.

```text
any branch                 LacusAccount (process)                      account service
 model/usage ─consume─▶ LacusUsage ─▶ reporter: stamp the signed-in
                                       account, add to lacus-usage.json
                                         │ POST v1/usage/report
                                         ├─────────────────────────────▶ 204 or 400: remove the batch
                                         │                               401: refresh once, resend
                                         │                               other: try again later
```

- **What is sent.** For each call: `id`, the SHA-256 of the `model/usage` fact's id in hex, so the same call counts once, a forked Session's copy included; `at`, the fact's commit time in ms; `tokens`, the call's `totalTokens`, or prompt plus completion tokens when the provider reports no total, capped at 100,000,000. Nothing of the conversation, the model or the provider.
- **Which calls.** `LacusUsage` is an optional branch part that LacusAccount registers through `partRegistry`, so every branch mounts one. It consumes `model/usage` live: its rebuild reads nothing and takes the branch's head as the cutoff, so the facts a branch already holds when it mounts (a restored or forked Session's, or ones made before this version) are not reported. Auxiliary calls and compaction summaries write no `model/usage` fact and are not counted.
- **Whose calls.** The reporter stamps a call with the account signed in when it stores the call, right after the fact; a call made with nobody signed in is dropped. It sends only the signed-in account's calls, so another account's calls wait for that account's next sign-in.
- **The outbox.** `lacus-usage.json` under the product root, written with mode 0600 under the file's lease, so the daemon and a CLI process can share it: `{"schemaVersion": 1, "unsent": [{"subject": "u_…", "call": {"id", "at", "tokens"}}]}`. Each write drops calls older than 7 days, which no window counts, and keeps the newest 5,000. A missing or unreadable file holds no calls. Unsent calls survive going offline and restarts; a call the process had not stored yet when it stopped is lost.
- **Sending.** The reporter sends what is left at start and after each new call, in batches of at most 200, oldest first. A 400 refuses a batch for good, so it is removed like a counted one. A rejected access token refreshes once (§2). An unreachable service, 5xx, 429 or another reply waits 30 s before the next try, doubling up to 15 min; new calls are still stored meanwhile. The service ignores an id it already has, so a batch sent twice counts once.

## 2. Decisions

- **The email code stays on the service's page.** The page is the device flow's verification page, so clients reuse the managed provider's device login and its attempt states unchanged and never see the emailed code. One email address is one account, and the account's name is that address by default.
- **The page shows the user code.** Finishing the link of someone else's attempt would sign their client in to your account, so the page asks you to check that the code matches the one your own client shows.
- **The service holds the mailbox's credentials.** The sending mailbox's SMTP account and password live only in the service's deployment; the client holds its own session tokens and nothing of the mailbox.
- **A build-time URL, not a secret.** `LACUS_ACCOUNT_URL` is a deployment address compiled into `dimcode`; it is not committed, as other build inputs. The Dim account wins when both are built in, since a process binds one managed provider.
- **Sign-out is local first.** The record is cleared before the service is told; a service that cannot be reached lets the old session expire on its own.
- **A rejected token recovers once.** A usage request or report that the service rejects refreshes once; a rejected refresh signs the account out, so a session the service ended shows as signed out.
- **The client counts usage.** The service cannot see calls made with the user's own keys, so the client reports counts, never content. Totals are kept per account, so every device signed in to it adds to the same page. Calls made while signed out, and history from before this version, are not counted.
- **No models yet.** The catalog is empty and `credential` reports an unknown model; plans and credits are reported for display. Models charged to the account's credits are a later stage.

## 3. Rule check

| Rule | How this design complies |
| --- | --- |
| Principles §4 rules 1–6, 9 | Writes no Timeline events, handovers, before callbacks or context changes. `LacusUsage` only consumes `model/usage` facts through its branch's Dispatcher, and its handler only queues the call; the reporter's task does the file and network work, stops when the plugin closes and is joined. Account state and unsent calls are the state of I/O resources, kept in files outside the Timeline. Handing a call over is a side effect of live facts only: the rebuild folds nothing and replays nothing ([plugin contract §5.2](../../../docs/design/plugin-contract.md#52-consuming-facts)). |
| Principles §4 rule 7 | Uses FileStorage, `partRegistry`, the branch's `dispatcher` and the public ManagedProviders/Provider services only. |
| Principles §4 rule 8 | No new mechanism requirement (§4). |
| Principles §1 | A process plugin of the App Server and its branch part; neither is a Capability. RPC methods only dispatch to `ManagedProviders`. |
| ADR 002 D1–D3 | The process owns the account and the outbox; each branch owns the ordered consumption of its own facts (D1). Dependencies are declared: FileStorage and `partRegistry` for the process, `dispatcher` for the branch part. The App Server gains no usage hook (D2), and no profile requires `LacusUsage` (D3). |
| ADR 002 D4 | Registration is structural (a build input and the product home); there are no business settings. |
| ADR 002 D5 | `ManagedProvider` retains its accepted Rust-only deviation. |

## 4. Requirements raised to mechanism owners

None.

## Appendix D. Acceptance

Verified by hand against the account service on a local MySQL and a local stand-in for the mail server, with `dimcode` built with `LACUS_ACCOUNT_URL` and an isolated home: `dimcode login` lists the account with the device method; a sign-in prints the login page's address and the user code; entering the emailed code on the page completes the attempt with the account, named by its email address; `account.usage` returns the free plan; `auth.json` holds `lacusAccount`, mode 0600; an access token that has expired by the client's clock or by the service's is refreshed and rotated; polling survives a restart of the service; an expired device code ends the attempt; sign-out ends the session at the service; a session revoked at the service reports `account_required` and then signed out. The Web workspace's Account settings, the terminal UI's `/login` and `dimcode login` were exercised on the same setup.
