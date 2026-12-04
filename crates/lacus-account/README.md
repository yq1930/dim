# lacus-account

The Lacus account provider (`lacus-account`) as a Rust rutis plugin. A user signs in on the Lacus account service's login page with a code sent to their email address; the plugin provides the host's `ManagedProvider` service for that account: the device login, the `lacusAccount` record in `auth.json`, token rotation, and the account's identity, plan and credits. While an account is signed in, it reports the token count of each model call, so the account page can show the account's usage. It serves no models, so its catalog is empty, and it offers no web search. See the [design](docs/design.md).

## Lacus build

`dimcode` installs the plugin with `lacus_account::row(base)` when it is compiled with `LACUS_ACCOUNT_URL`, the account service's http(s) base URL, and without the Dim account's client IDs; with both, the Dim account wins, as a process binds one managed provider. A URL that is not http(s) stops `dimcode` at start. See the [managed provider boundary](../../docs/architecture/development.md#managed-provider-boundary).

```bash
LACUS_ACCOUNT_URL=https://account.example.com cargo build --release -p dimcode
target/release/dimcode --home /path/to/development-home login lacus-account
target/release/dimcode --home /path/to/development-home account lacus-account
```

The Web workspace's Account settings, the terminal UI's `/login` and `dimcode login` show the login page's address, as a link and a QR code, and the attempt's user code, which the page repeats.

## Verification

The plugin was verified against a local account service and a local stand-in for the mail server: device login with an emailed code, identity, usage, the `auth.json` record and its permissions, refresh of an expired access token, and a session the service revoked, which signs the account out. See [Acceptance](docs/design.md#appendix-d-acceptance).
