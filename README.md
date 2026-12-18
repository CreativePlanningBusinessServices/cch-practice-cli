# cch-practice-cli

A single-binary Rust CLI for the CCH Axcess APIs published at
<https://developers.cchaxcess.com/apis>, built for AI agents and scripting. It covers
every API listed there (32 APIs, 585 operations) plus the 32 APIs the portal serves
without listing them (778 more operations), with multi-account OAuth, an offline catalog
for discovery, and a `raw` escape hatch. stdout is always exactly one JSON value
(errors are JSON on stderr too), so every command is pipeable to `jq`. Modeled on
[`netsuite-cli`](https://github.com/CreativePlanningBusinessServices/netsuite-cli).

```bash
cch-practice-cli api search invoice
cch-practice-cli api describe billing get-open-invoices
cch-practice-cli billing get-open-invoices --data '{"ClientGuid":"<guid>","PageIndex":1,"PageSize":50}'
```

## Install

**Release zip:** download the archive for your platform from the
[latest release](../../releases/latest), unzip, and put `cch-practice-cli` on your
`PATH`. Prebuilt for `aarch64-apple-darwin`, `x86_64-apple-darwin` and
`x86_64-pc-windows-msvc`.

**From source:**

```bash
cargo install --path .
```

Credentials live in the OS keychain (macOS Keychain, Windows Credential Manager). Linux
has no keyring backend wired up, so it is supported for CI only.

## Bootstrap (once per machine)

You need three things from CCH Axcess, plus a login:

| Value | Where it comes from |
| --- | --- |
| Client id and client secret | The OAuth client application your firm registered in CCH Axcess |
| Redirect URI | One registered on that client application (see below) |
| Integrator key | Your firm's subscription key from the [developer portal](https://developers.cchaxcess.com) |

```bash
cch-practice-cli account add prod --client-id <clientId>
cch-practice-cli account test
```

`account add` prompts for the client secret and the integrator key (or reads
`CCH_PRACTICE_CLI_CLIENT_SECRET` and `CCH_PRACTICE_CLI_INTEGRATOR_KEY`); they are never
command-line flags. It then opens the CCH Axcess login page, catches the redirect and
exchanges the authorization code for tokens.

The redirect URI must be one registered on the client application, matched exactly
(letter case aside):

- **Default:** `http://localhost:8899/callback`. Change the port with `--port` and
  register that URL instead.
- **Another URL on this machine:** `--redirect-uri` with `localhost`, `127.0.0.1` or
  `redirect.localtest.me`, over `http` or `https`. The CLI listens on exactly that URL.
  An `https` one is served with a throwaway self-signed certificate, so the browser
  shows a warning you have to click through.
- **A relay page:** see below.
- **`--paste`:** no listener. Copy the URL the browser ends on and paste it into the
  terminal.

### Callback through a relay page

When nobody can add a localhost URL to the client application but one of its registered
redirect URIs is a page you control (for example the callback of another integration
that shares the application), pass that URL:

```bash
cch-practice-cli account add prod --client-id <clientId> \
  --redirect-uri 'https://example.com/oauth/callback?app=1'
```

The CLI sends that URL as `redirect_uri` in both the authorize request and the token
exchange, and listens on `http://localhost:<port>/callback`. The relay page has one job:
send the browser on to `http://localhost:<port>/callback` with the same query string CCH
sent it (`code` and `state`, or `error` and `error_description`). Every login the CLI
starts has a `state` beginning with `cli-`, so a page that is also a live integration's
callback can relay only those and handle the rest as before. Keep the relay target
hard-coded; taking it from a query parameter would make the page an open redirector.
This is the same convention `salesforce-cli` uses. `--paste` still works through a
relay: the browser lands on the localhost URL whether or not anything is listening.

The relay must not exchange the code itself. A code is single-use, and exchanging it
would also replace whatever refresh token the other integration has stored.

`--redirect-uri` accepts any https URL, or http on this machine only.

`--scope` overrides the requested scopes. The default is
`openid offline_access IDInfo CCHAxcess_Profile CCHAxcess_data_writeaccess`;
`offline_access` is what yields a refresh token.

The first account added becomes the default. Select another with `--account <alias>` or
`CCH_PRACTICE_ACCOUNT`, and manage them with `account list`, `account set-default` and
`account remove`.

### How authentication works

Each request carries two things: an OAuth 2.0 bearer token for the user who logged in,
and the integrator key in the `IntegratorKey` header (`Ocp-Apim-Subscription-Key` on the
APIs that use that name instead). The access token is cached in the keychain and renewed
with the refresh token when it expires. CCH issues a new refresh token on every renewal,
so the CLI stores the new one each time and serializes renewals across processes with a
lock file next to the config.

The config file (alias, client id, redirect URI, scopes) holds no secrets. Its location
can be overridden with `CCH_PRACTICE_CLI_CONFIG`.

## Commands

Every API is a subcommand, and every operation is a subcommand of its API:

```bash
cch-practice-cli <api> <operation> [--<parameter> <value>]... [--data '<json>']
```

| Command | Purpose |
| --- | --- |
| `api list` | Every API with its operation count |
| `api ops <api> [--search <text>]` | One API's operations |
| `api search <text>` | Find operations across all APIs by name, title or path |
| `api describe <api> <operation>` | Request line, parameters and their flags, body types, sample body, docs link |
| `<api> <operation> ...` | Call an operation (see `cch-practice-cli <api> --help`) |
| `<graphql-api> query --query <doc>` | Run a GraphQL document against a GraphQL API |
| `raw <METHOD> <path>` | Any request to the gateway, for paths outside the catalog |
| `account add\|list\|set-default\|remove\|test` | Manage stored accounts |
| `config get\|set` | Persisted settings (`default_account`) |
| `skill install` | Install the bundled agent skill into your Claude skills directory |
| `update [--check]` | Self-update from GitHub releases |

Flags shared by every operation:

| Flag | Meaning |
| --- | --- |
| `--data <json\|@file\|->` | JSON request body |
| `--form name=value\|name=@file` | Multipart field (repeatable) |
| `--body-file <file> [--content-type <type>]` | Send a file verbatim as the body |
| `--query key=value` | Extra query parameter (repeatable) |
| `--header 'Name: value'` | Extra request header (repeatable) |
| `--output <file>` | Write the response body to a file instead of stdout |
| `--account <alias>` | Use this account instead of the default |
| `--pretty` | Indent the JSON output |

An operation's own path, query and header parameters become flags named after them in
kebab-case (`clientContactGuid` is `--client-contact-guid`, `$filter` is `--filter`,
the `X-Tenant-Id` header is `--x-tenant-id`). A parameter whose name would collide with
a shared flag gets its kind as a prefix: the path parameter `account` is
`--path-account`, the query parameter `version` is `--query-version`.

### The APIs

`cch-practice-cli api list` prints these tables as JSON (`listed` tells the two groups
apart). The full operation list is in [docs/api-inventory.md](docs/api-inventory.md).

Listed on the portal's APIs page:

| API | Operations | Portal name |
| --- | ---: | --- |
| `audit-engagement-v1` | GraphQL | Audit Engagement API v1 |
| `audit-engagement-v2` | GraphQL | Audit Engagement API v2 |
| `auth-login` | 3 | Authentication Login |
| `auth-session` | 3 | Authentication Session and Password |
| `client` | 42 | Client |
| `client-associate` | 1 | Client Associate |
| `client-contact` | 9 | Client Contact |
| `client-note` | 5 | Client Note |
| `firm` | 64 | Common Firm Configuration |
| `data-scan` | 4 | Data Scan |
| `document` | 42 | Document and Portal |
| `event-subscription` | 6 | Event Subscription Management API (BETA) |
| `event-notification` | 11 | EventNotificationsManagementAPI |
| `iq` | 11 | iQ |
| `notification` | 3 | Notification |
| `data-access` | 147 | Oip-data-access |
| `billing` | 2 | Practice Billing and Accounts Receivable |
| `mailing-list` | 11 | Practice Client Mailing List |
| `email-invoice` | 2 | Practice Email Invoice Recipient |
| `service-code` | 11 | Practice Service Code Structure |
| `time-capture` | 20 | Practice Time Capture |
| `time-capture-v2` | 5 | Practice Time Capture V2 |
| `staff` | 27 | Staff |
| `efile-status` | 8 | Tax Return eFile Status |
| `tax-v1` | 17 | Tax Services V1 (Deprecated) |
| `tax` | 38 | Tax Services v2 |
| `tax-search` | 2 | TaxSearch |
| `scan-optimizer-signalr` | 4 | WK Axcess Scan Optimizer SignalR WebSocket Proxy |
| `workflow-firm` | 19 | Workflow Firm Services |
| `workflow-scheduler` | 5 | Workflow Scheduler Services |
| `workflow-task` | 57 | Workflow Task Services |
| `workstream` | 6 | Workstream Projects |

Unlisted: the portal's backend returns these to a signed-in developer but its APIs page
does not show them. They include internal, demo and newer services, so expect some to
refuse a firm's integrator key or to need a separate entitlement. They are called
exactly like the listed ones.

| API | Operations | Portal name |
| --- | ---: | --- |
| `bbt-pcs-tool` | 44 | BBT PCSTool Prod |
| `bbt-return-dashboard` | 11 | BBT Return Dashboard |
| `bbt-return-manager` | 83 | BBT Return Manager |
| `bbt-tax-prep` | 31 | BBT TaxPrep |
| `iq-event-manager` | 87 | CCHIQ Web API v1.0 |
| `iq-internal` | 17 | iQ Internal API |
| `licensing` | 8 | Licensing Service Api |
| `nextgen-data-access` | 3 | NextGen-data-access |
| `permissions` | 66 | PermissionsAdministration |
| `platform-demo` | 5 | Platform Demo |
| `platform-demo-secondary` | 5 | Platform Demo - Secondary |
| `practice-internal` | 2 | Practice Internal APIs |
| `practice-invoicing` | 2 | Practice Invoicing |
| `time-capture-transactions` | 27 | Practice TimeCapture Transactions |
| `practice-workflow` | 30 | Practice Workflow Integration API Service |
| `privileges` | 4 | Privileges |
| `profile` | GraphQL | Profile Service v1 |
| `publisher` | 14 | Publisher API |
| `quickstart` | 67 | QuickstartAPI |
| `realm` | 20 | Realm Service |
| `staff-graphql` | 1 | Staff GraphQL |
| `tax-forms-usage` | 1 | Tax Forms Usage |
| `tax-k1` | 35 | Tax k1api |
| `tax-prep` | 84 | TaxPrepAPItpw-prod |
| `virus-scan` | 5 | Virus Scan API |
| `scan-optimizer` | 63 | WK Axcess Scan Optimizer API |
| `scan-optimizer-v2` | 3 | WK Axcess Scan Optimizer generic API |
| `scan-optimizer-signalr-hub` | 3 | WK Axcess Scan Optimizer SignalR |
| `scan-optimizer-signalr-negotiate` | 2 | WK Axcess Scan Optimizer SignalR Negotiate |
| `wksupport` | 3 | wksupport |
| `workflow-integration` | 5 | Workflow Integration API Service |
| `workflow-migration` | 47 | Workflow Migration API Services |

## Exit codes

| Code | `kind` | Meaning |
| --- | --- | --- |
| 0 | | Success; the result is on stdout |
| 1 | `api` | CCH returned an error status (`status`, `message`, raw body in `details`) |
| 2 | `usage` | Bad invocation or local input; nothing was sent |
| 3 | `auth` | Missing or rejected credentials; run `account add` again |
| 4 | `network` | The request could not be sent or the response could not be read |

The older services (`/api/*Service`) answer some rejected requests with HTTP 200 and an
HTML "Request Error" page. The CLI recognizes that page and reports an `api` error with
`status: 200` instead of printing the page as a result.

A 401 is retried once with a refreshed token. A 429 is retried after the wait CCH asks
for. A 5xx is retried with backoff only for `GET`, `HEAD` and `OPTIONS`, so a failed
write is never silently sent twice.

## The catalog

The operations are not hand-written commands. `catalog/` holds one text file per listed
API and `catalog/unlisted/` one per unlisted API, one operation per line (name, method,
URL template, parameters, headers, body types, title), exported from the developer
portal on 2026-12-18 and compiled into the binary.
`catalog/samples.txt` holds the portal's compact sample request bodies; their values are
placeholders. The file format is documented at the top of `src/catalog.rs`.

To add or correct an operation, edit its line and run `cargo test`: the tests pin every
API's operation count and check that slugs are unique, URL templates and parameters
agree, and generated flags do not collide.

## Development

```bash
cargo test
cargo fmt --check
cargo clippy --all-targets -- -D warnings
```

After editing `catalog/`, regenerate the inventory document with `scripts/inventory.py`
(a test fails when it is stale).

Tests run against local mock servers and an in-memory secret store; none needs a CCH
account or touches the real keychain. `CCH_PRACTICE_API_BASE` and
`CCH_PRACTICE_LOGIN_BASE` redirect the gateway and the login service for local testing.

### Release procedure

1. Bump `version` in `Cargo.toml`, run `cargo build` to refresh `Cargo.lock`, commit.
2. Tag `vX.Y.Z` and push the tag. The release workflow builds the macOS and Windows
   archives and attaches them to a GitHub release, which `cch-practice-cli update` reads.
