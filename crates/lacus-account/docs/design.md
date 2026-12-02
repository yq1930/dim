# LacusAccount design

Status: implemented. The Lacus account (`lacus-account`) as a Rust process plugin of the App Server: sign-in by scanning a WeChat QR code that the Lacus account service hands out, and the account's identity, plan and credits. It binds the same managed provider seam as the Dim account ([DimOAuth design](../../dim-oauth/docs/design.md)); a process binds one of the two.

## 1. Structure

```text
dim-app-server process tree (`dimcode` built with LACUS_ACCOUNT_URL, product home set)

  FileStorage ──▶ LacusAccount ──provides──▶ Arc<dyn ManagedProvider>
                      │                             │
                      │ HTTP(S)   ManagedProviders ◀── ManagedProviderBinding
                      ▼                │
          Lacus account service        ├── account.* RPC (management)
          (WeChat service account      └── Provider service: empty catalog
           callback, QR codes, plans)
```

| Part | Owns |
| --- | --- |
| `LacusAccount` (this crate) | Device login attempts and their polling, the `lacusAccount` record of `auth.json`, access-token refresh under the file lease, usage requests; its accepted work |
| Lacus account service (a separate deployment) | The WeChat service account's credentials and callback, QR codes and scans, users, sessions, plans and credits |
| `ManagedProvider`, `ManagedProviderBinding`, `ManagedProviders` | As for the Dim account ([DimOAuth design §1](../../dim-oauth/docs/design.md#1-structure)) |

### 1.1 Sign-in

```text
client          LacusAccount                 account service            WeChat
  │ account.login.begin │                           │                      │
  │────────────────────▶│ POST /v1/device/authorize │                      │
  │                     │──────────────────────────▶│ temporary QR code    │
  │                     │◀──────────────────────────│◀─────────────────────│
  │◀────────────────────│ attempt, verificationUri(Complete), userCode     │
  │ draws the QR code   │ POST /v1/device/token every `interval` s         │
  │                     │──────────────────────────▶│ authorization_pending│
  │                user scans the code with WeChat  │◀──── scan event ─────│
  │                     │                           │── reply: the code ──▶│
  │                     │──────────────────────────▶│                      │
  │                     │◀── tokens and account ────│                      │
  │ account.login.status: completed (new credential epoch)                 │
```

`verificationUriComplete` is the QR code's content (`http://weixin.qq.com/q/…`), which the clients draw; `verificationUri` opens the code's image. The login methods are `["device"]`; the browser methods reject their input. `slow_down` adds two seconds to the interval; `expired_token` expires the attempt; any other rejection fails it with `lacus_device_error`, and a record that cannot be written with `lacus_store_error`. Unreachable service, 5xx and 429 replies keep polling until the attempt's deadline. Cancellation, sign-out and unload cancel pending attempts.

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
| `GET v1/usage` | bearer access token | the [usage DTO](../../dim-app-server/README.md#managed-provider-plugins): `plan`, `credits`, `windows`, `features`; 401 when the token is rejected |
| `POST v1/logout` | bearer access token | 2xx, or 401 for a session already gone |

## 2. Decisions

- **The device flow carries the WeChat scan.** A WeChat service account's temporary parametric QR code is the verification URI and its scan the authorization, so clients reuse the managed provider's device login and its attempt states unchanged.
- **The service holds the WeChat credentials.** The service account's AppSecret, token and message key live only in the service's deployment; the client holds its own session tokens and nothing from WeChat. A WeChat service account cannot read a user's nickname or avatar, so the service names the account.
- **A build-time URL, not a secret.** `LACUS_ACCOUNT_URL` is a deployment address compiled into `dimcode`; it is not committed, as other build inputs. The Dim account wins when both are built in, since a process binds one managed provider.
- **Sign-out is local first.** The record is cleared before the service is told; a service that cannot be reached lets the old session expire on its own.
- **A rejected token recovers once.** Usage that the service rejects refreshes once; a rejected refresh signs the account out, so a session the service ended shows as signed out.
- **No models yet.** The catalog is empty and `credential` reports an unknown model; plans and credits are reported for display. Models charged to the account's credits are a later stage.

## 3. Rule check

| Rule | How this design complies |
| --- | --- |
| Principles §4 rules 1–6, 9 | No Timeline events, handovers, before callbacks or context changes; account state is process state outside the Timeline. |
| Principles §4 rule 7 | Uses FileStorage and the public ManagedProviders/Provider services only. |
| Principles §4 rule 8 | No new mechanism requirement (§4). |
| Principles §1 | A process plugin of the App Server; RPC methods only dispatch to `ManagedProviders`. |
| ADR 002 D1–D3 | Process scope; its only dependency, FileStorage, is a declared process service. |
| ADR 002 D4 | Registration is structural (a build input and the product home); there are no business settings. |
| ADR 002 D5 | `ManagedProvider` retains its accepted Rust-only deviation. |

## 4. Requirements raised to mechanism owners

None.

## Appendix D. Acceptance

Verified by hand against the account service on a local MySQL and a local stand-in for the WeChat API, with `dimcode` built with `LACUS_ACCOUNT_URL` and an isolated home: `account.providers` lists the account with the device method; `account.login.begin` returns the QR code; a simulated scan completes the attempt with the account; `account.usage` returns the plan and credits; `auth.json` holds only `lacusAccount` beside the other owners' fields, mode 0600; an expired access token is refreshed and rotated; a session revoked at the service reports `account_required` and then signed out. The Web workspace's Account settings, the terminal UI's `/login` and `dimcode login` were exercised on the same setup.
