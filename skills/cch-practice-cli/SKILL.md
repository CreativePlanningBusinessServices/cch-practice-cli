---
name: cch-practice-cli
description: Use when a task needs CCH Axcess data or actions from the command line — Practice time entries, billing and open invoices, service codes, clients, client contacts and notes, staff, firm setup lists, Workstream projects, Workflow tasks, Document files, tax returns and e-file status, or any other CCH Axcess API call. Covers finding the right operation among the 1,363 catalogued ones, bootstrapping an account, request-body recipes, and triaging errors by exit code.
---

# cch-practice-cli

Single-binary CLI for the CCH Axcess APIs served by the developer portal at
https://developers.cchaxcess.com: the 32 listed on its APIs page (585 operations) and 32
unlisted ones (778 operations). stdout is always exactly
one JSON value; errors are JSON on stderr. Add `--pretty` for humans.

Every API is a subcommand and every operation is a subcommand of it:

```bash
cch-practice-cli <api> <operation> [--<parameter> <value>]... [--data '<json>']
```

## Find the operation first

Discovery needs no account and no network. Do not guess operation names.

| You need | Command |
| --- | --- |
| All APIs with operation counts | `cch-practice-cli api list` |
| One API's operations | `cch-practice-cli api ops <api> [--search <text>]` |
| An operation anywhere, by name or path | `cch-practice-cli api search <text>` |
| Request line, parameters, flags, sample body, docs link | `cch-practice-cli api describe <api> <operation>` |
| A path the catalog does not have | `cch-practice-cli raw <METHOD> <path> ...` |

`api describe` returns `command` (the exact invocation), `pathParameters`,
`queryParameters` and `headerParameters` with their `--flag` names, `sampleRequestBody` when the portal
publishes a compact one, and `documentation`, the developer-portal page with the full
request and response schemas (portal sign-in required).

The APIs, by slug:

| Area | APIs |
| --- | --- |
| Practice | `time-capture`, `time-capture-v2`, `billing`, `service-code`, `mailing-list`, `email-invoice`, `workstream` |
| Clients and firm | `client`, `client-contact`, `client-associate`, `client-note`, `staff`, `firm`, `notification` |
| Documents | `document` |
| Tax | `tax` (current), `tax-v1` (deprecated), `efile-status`, `data-scan`, `tax-search`, `iq` |
| Workflow | `workflow-task`, `workflow-firm`, `workflow-scheduler` |
| Bulk extracts | `data-access` |
| Events | `event-subscription` (beta), `event-notification` |
| GraphQL | `audit-engagement-v1`, `audit-engagement-v2` |
| Rarely needed | `auth-login`, `auth-session` (legacy login), `scan-optimizer-signalr` |

Unlisted APIs (`"listed": false` in `api list`) are served by the portal but not shown on
its APIs page. Prefer a listed API when one does the job; an unlisted one may refuse the
firm's key or need a separate entitlement.

| Area | Unlisted APIs |
| --- | --- |
| Practice | `time-capture-transactions` (newer time entry REST API), `practice-invoicing`, `practice-workflow`, `practice-internal`, `privileges` (client access) |
| Firm and staff | `licensing`, `permissions`, `quickstart`, `realm`, `staff-graphql`, `profile` (GraphQL) |
| Tax | `tax-prep` (calc sessions), `tax-k1`, `tax-forms-usage`, `bbt-tax-prep`, `bbt-return-manager`, `bbt-return-dashboard`, `bbt-pcs-tool` |
| iQ | `iq-event-manager`, `iq-internal` |
| Workflow | `workflow-integration`, `workflow-migration` |
| Scanning | `scan-optimizer`, `scan-optimizer-v2`, `scan-optimizer-signalr-hub`, `scan-optimizer-signalr-negotiate`, `virus-scan` |
| Other | `publisher`, `nextgen-data-access`, `wksupport`, `platform-demo`, `platform-demo-secondary` |

Operation names are the portal's own, kebab-cased, so they are long
(`gets-the-list-of-client-emails-based-on-the-client-id`). The portal spelling works too
(`workflow-task GetV21Task` is `workflow-task get-v21-task`).

## Bootstrap (once per machine)

```bash
cch-practice-cli account add prod --client-id <clientId> [--redirect-uri <registered URI>]
cch-practice-cli account test        # fetches the signed-in user's staff profile
```

`account add` prompts for two secrets, or reads them from
`$CCH_PRACTICE_CLI_CLIENT_SECRET` and `$CCH_PRACTICE_CLI_INTEGRATOR_KEY`. They are never
flags. It then opens the CCH Axcess login in a browser.

- **Client id and client secret:** from the OAuth client application the firm registered
  in CCH Axcess.
- **Integrator key:** the firm's subscription key from the developer portal.
- **Redirect URI:** must be registered on that application, matched exactly. The default
  is `http://localhost:8899/callback` (`--port` changes the port). A `--redirect-uri` on
  `localhost`, `127.0.0.1` or `redirect.localtest.me` is served by the CLI itself (an
  `https` one shows a certificate warning: proceed).
- **Relay page:** any other `--redirect-uri` is a page that must forward the browser to
  `http://localhost:<port>/callback` with the same query string. CLI logins carry a
  `state` starting with `cli-` so the page can tell them apart. Use this when the only
  registered URI belongs to another integration.
- **`--paste`:** copy the URL the browser ends on and paste it into the terminal.

The first account added is the default; select another with `--account <alias>` or
`$CCH_PRACTICE_ACCOUNT`. The login is per person: calls act as the user who logged in,
with that user's CCH Axcess permissions.

## Recipes

- **Describe before you POST.** Most reads are POSTs with a JSON filter body. Run
  `api describe` and start from `sampleRequestBody`, deleting fields you do not need.
  Sample values are placeholders.
- **Find a client:** `cch-practice-cli client search-clients-based-on-search-parameters --action Search --data '{"Filters":[...],"PageIndex":1,"PageSize":100,"RecordCountRequired":true}'`.
  Filter `Field` and `Operator` are numeric codes; look them up through the operation's
  `documentation` link.
- **Most operations key on a GUID, not the client id.** Get `ClientGuid` from a client
  search or from the recent-clients list (below), then pass it on.
- **Open invoices:** `cch-practice-cli billing get-open-invoices --data '{"ClientGuid":"<guid>","PageIndex":1,"PageSize":50}'`.
- **Time entries:** `cch-practice-cli time-capture retrieves-the-transaction --data '{"Dates":["/Date(<ms>)/"],"StaffGuids":["<guid>"]}'`.
  `Dates` takes one stamp per day wanted, where `<ms>` is that day's midnight UTC in
  milliseconds with no offset suffix. A whole year of stamps for a few staff works in one
  call. Without `StaffGuids` (or another filter from the sample body) a day is every entry
  in the firm, which can be thousands. See "Time entries" under Gotchas before trusting
  the dates or departments in the answer.
- **Start a session with `account test`.** It proves the token and the integrator key in
  one call and returns the signed-in user's staff record, whose `Guid` is the
  `StaffGuid` other operations want.
- **Lookup lists** (offices, departments, client types, service codes): `firm`, `service-code`
  and the `time-capture get-*-lookup` operations.
- **Staff in a department:** `firm get-all-firm-departments-within-the-firm` lists the
  departments; `staff search-for-staff --data '{"Filters":[],"PageIndex":1,"PageSize":1000,"RecordCountRequired":true}'`
  returns each person's `Guid`, `FirmDepartmentName` and `FirmDepartmentGuid`. A page holds
  at most 1,000 people, so keep going while `TotalRecordCount` is higher than what you
  have. `staff get-all-staff-for-lookup` returns only `Guid` and `Name`.
- **Paging:** the caller pages with `PageIndex` and `PageSize` in the body (or `--page-index`
  style flags on a few GETs). There is no `--all`; loop until a page comes back short.
- **OData-style GETs** (`tax get-returns` and friends): `--filter "TaxYear eq '2025'"`
  (the year is a string, and most of these reject a call with no filter), plus
  `--orderby`, `--top`, `--skip` where the operation lists them.
- **Client lookups by id need the sub id too.** A client is identified by `ClientId` plus
  `SubId`; the `…-based-on-the-client-id-and-sub-id` operations take both. `client
  gets-modle-view-data-for-passed-parameter` lists recent clients with `ClientGuid`,
  `ClientId` and `SubId`.
- **Dates in older services** use the .NET form `"/Date(1735689600000-0600)/"`
  (milliseconds since 1970 plus an offset); newer ones use ISO 8601. To read one, add its
  own offset to the milliseconds. The offset changes with daylight time, so a fixed
  offset puts half the year's midnight stamps on the previous day.
- **Body sources:** `--data '<json>'`, `--data @file.json`, `--data -` (stdin). For
  non-JSON uploads use `--body-file <file> --content-type <type>` or repeatable
  `--form name=value` / `--form name=@file`.
- **Downloads:** add `--output <file>`; the command prints `{written, bytes, contentType}`.
  The file is created before the request is sent, so an existing or unwritable path is a
  usage error with nothing sent, and a failed request leaves no file behind.
- **Anything extra:** `--query key=value` and `--header 'Name: value'` are accepted by every
  operation.
- **GraphQL APIs:** `cch-practice-cli audit-engagement-v2 query --query '<document>' [--variables '<json>']`.

## Errors: exit code → action

| Exit | `kind` | What to do |
| --- | --- | --- |
| 1 | `api` | CCH rejected the call. Read `status`, `message` and `details[0]` (the raw error body). 400: fix the body against `api describe`. 403: the user lacks the permission or the firm lacks the license. 404: wrong GUID or id. |
| 2 | `usage` | Bad invocation: unknown operation, missing parameter, invalid JSON, no account selected. Fix the command; nothing was sent. |
| 3 | `auth` | No stored credentials, or the refresh token was rejected. Run `cch-practice-cli account add <alias> ...` again. |
| 4 | `network` | Could not reach CCH. Retry. |

The older services answer some rejected requests with HTTP 200 and an HTML "Request
Error" page. The CLI reports that as an `api` error with `status: 200`; it usually means
the credentials or the request body were not accepted, so run `account test` first.

A 401 is retried once with a fresh token and a 429 is retried after the wait CCH asks
for, so neither needs handling. A 5xx is retried only on reads: after a failed write,
check whether it took effect before sending it again.

## Gotchas

- Writes are real. There is no sandbox flag: every account points at the firm it logged
  in to. Confirm creates, updates and deletes with the user first.
- Several "get" operations are POSTs and several deletes are POSTs with a body. Trust
  the `method` in `api describe`, not the name.
- Every parameter in an operation's URL template is required, in the path or in the
  template's query string, even where the portal does not mark it so: the gateway answers
  404 "Resource not found" without it.
- A 401 "invalid subscription key" or a 403 naming a missing licence or scope is about
  the firm's entitlements, not the request: the integrator key is subscribed per product
  and CCH licences features per firm. Do not retry; tell the user which API it was.
- A parameter named like a shared flag is prefixed with its kind: `--path-account`,
  `--query-version`. Take flag names from `api describe`, not from the parameter name.
- Unlisted APIs whose operations the portal auto-named use method-and-path names
  (`get-job-job-id-status` for `GET /Job/{jobId}/status`); find them with
  `api ops <api> --search <path fragment>`.
- Some calls are slow: a few took 15 to 30 seconds in testing. Do not treat a pause as a
  hang, and do not start the same write twice.
- A health-check operation answering on an unlisted API shows the key reaches that API,
  not that its other operations are allowed.
- Time entries (`time-capture retrieves-the-transaction`):
  - A `Dates` stamp with an offset must carry the firm's own offset on that date
    (`-0600` in winter and `-0500` in summer for a Central-time firm). Any other offset
    returns no entries and no error. The plain `/Date(<ms>)/` form at midnight UTC avoids
    the question.
  - Sending several offsets for each day to cover every time zone fails on the day US
    clocks go back (the first Sunday of November): a request holding both the `-0600` and
    the `-0700` stamp for that day answers 500 "An error occurred while retrieving the
    transaction details". Each stamp alone works, and so does the plain form.
  - `StaffDepartmentName`, `StaffOfficeName` and `StaffBusinessUnitName` are the person's
    current assignment, not the one they had on the entry's date. To follow a department
    over time, select by `StaffGuid`.
  - `AdjustedAmount` is the entry's WIP value and `IsBillable` separates client time
    from firm time. `BilledAmount` is filled once the entry is invoiced, so
    `BilledAmount - AdjustedAmount` is the entry's write-up or write-down.
    `AccountingPeriod` came back unset (year 1) on every entry.
  - The entry carries no invoice id or invoice date. On a billed entry `LastUpdatedDtTm`
    is when it was marked billed, unless it was edited afterwards. That is the posting
    time, not the invoice date: month-end invoices dated the last day of a month were
    posted up to five days into the next one. To total a month's invoicing, count the
    entries updated in the first days of the next month with it, and check the boundary
    against `billing get-current-balance-and-invoice-details` for a few clients.
  - No field separates a written-off entry from open WIP. Both are billable entries
    with no `BilledAmount`.
  - Everything matching comes back in one response unless the body sends `PageIndex`
    (from 1) and `PageSize`. `TotalRecordCount` is filled only on page 1 of a paged
    call and is 0 otherwise.
- `staff search-for-staff` returns whole HR records: salary, tax id, emergency contact.
  Keep only the fields the task needs and do not save the full response.
- No operation tried lists a client's past invoices by date.
  `billing get-current-balance-and-invoice-details` gives the balance and the date and
  amount of the latest invoice only, `billing get-open-invoices` gives unpaid ones, and
  `practice-invoicing invoice-lookup` (unlisted) wants invoice GUIDs you would already
  need to have. Billed amounts by month can be rebuilt from time entries (see above).
- `data-access` may not be reachable. Its read-only status operations
  (`refresh-status-v1`, `refresh-details-v1`, `request-status-v2`) answered with a
  gateway "404 Not Found" page in testing. Try `data-access refresh-status-v1` before
  planning around an extract. The extract requests themselves start a job and were not
  tried.
- `data-access` has one operation per data set and version (`wip-request-v1`,
  `wip-request-v2`). List a data set's versions with `api ops data-access --search <name>`.
- `tax-v1`, `auth-login` and `auth-session` exist for completeness. Use `tax` and the
  OAuth account instead.
- The refresh token rotates on every refresh. Do not copy an account's keychain entry to
  another machine; log in there instead.
