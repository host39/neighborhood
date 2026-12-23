# What Covers Each Requirement

Every [requirement](./requirements.md) with what covers it. All of it can be done in the web app, except where a row says otherwise. The routes are described in the [OpenAPI document](../openapi.md).

## Administration and Resident Services

| Requirement | State |
| --- | --- |
| Register households and their floor area | Done: `/api/households`. Whole square feet |
| Say who lives where | Done: `/api/households/{id}/members`. One person can belong to several households |
| Set a monthly rate for a square foot | Done: `/api/rates/{month}`, from that month until a later rate |
| Issue bills, understandable from rate and area | Done: `/api/bills/issue`. Each bill keeps its area, rate and amount. Running it again bills nobody twice, and a wrong bill can be voided with a reason |
| Extra charges, due dates and late fees | Done: `/api/billing/charges` and `/api/billing/terms`. New bills take them over, and issued ones keep what they were made with |
| Payments | Done as bookkeeping: administrators mark a bill as paid, or take that back, at `/api/bills/{id}/payment`. No money moves through the app |
| Reminders | Done: by hand at `/api/bills/{id}/reminder`, and once by itself some days before the due date |
| Accounting | Deferred: not specified |
| Open help-desk tickets | Done: `/api/tickets` with a category and urgency, private to the author, the committee and whoever has the ticket |
| Give tickets to people | Done: the committee assigns a ticket to one of its own or to maintenance staff, who see only their tickets ([ADR-006](../adr/006-roles-and-residency.md)) |
| Tell administrators about new tickets | Done: every administrator and committee member gets a notification when the author opens a ticket or opens it again, and can turn that off in `/api/settings` |
| Add amenities and reserve them | Done: `/api/amenities`, `/api/slots`, `/api/reservations` |
| Capacity and timing rules | Done with a simple default: the committee publishes slots with a number of places, and a household takes one place in a slot |

## At the Gate

| Requirement | State |
| --- | --- |
| A pass made in advance | Done: `/api/passes` returns an eight-character code. A single pass lets one visit in |
| A recurring pass for regular help | Done: the same route with days and hours |
| Guests, deliveries, cabs and regular help without a workflow each | Done: a `kind` on the pass or the request |
| Staff can tell whether a pass is good | Done: `/api/passes/check` and `/api/passes/admit` say yes, or which reason speaks against it |
| Record a visitor without a pass, with a photo where useful | Done: `/api/visitor-requests` and its `/photo` |
| The resident approves or denies, and the gate sees it | Done: pending, approved, denied, expired and admitted are separate states. The first answer counts |
| Reach the resident at once | Done: open clients hear of it at once on `/api/events`, and closed ones by push once the server has a key ([ADR-007](../adr/007-live-news-and-push.md)). The gate sees the answer on the same stream |

## Neighbors, Posts and Attention

| Requirement | State |
| --- | --- |
| Find neighbors and write to them | Done: `/api/directory` and `/api/conversations`. Messages are encrypted from device to device ([ADR-008](../adr/008-encrypted-messages.md)) |
| Messages on by default, with opting out and blocking | Done: a message to somebody who blocked the sender or turned messages off is refused, not hidden |
| Calls off by default | Done: "calls" shows the person's phone number to neighbors. Calls inside the app are deferred: not specified |
| Community and resident posts | Done: `/api/posts` |
| Announcements notify by default, neighbors' only when followed | Done: `/api/settings` and `/api/directory/{userId}/follow` |

## The Product

| Requirement | State |
| --- | --- |
| Self-hosted | Done: one API image and Postgres ([container deployment](../deployment-container.md)) |
| Fast on phones, with or without Tauri | Done as a web app that can be installed, without Tauri. Measured in [ADR-009](../adr/009-web-app-on-every-device.md) |

## Left Out of the Screens

The designs show more than the requirements ask for. These have no data behind them yet: one search over everything, a list of visitors expected today, several gates and passes as QR codes.

Optional hardening waits for a decision in [#17](https://github.com/host39/neighborhood/issues/17).

## Defaults Chosen While Building

These were not specified. Each is one constant or setting.

| Default | Where |
| --- | --- |
| A visitor request waits 15 minutes, an approval lasts 60 | `packages/core/src/domains/gate/entities.rs` |
| A single pass lasts at most 30 days, a recurring one a year | `packages/core/src/domains/gate/pass.rs` |
| Visitor records are kept 90 days | `VISITOR_RETENTION_DAYS` |
| Notifications are kept 90 days | `packages/core/src/domains/notification/service.rs` |
| Ten devices for each person are told by push, and one is forgotten after 90 days without the app opening | `packages/core/src/domains/push/service.rs` |
| Messages are locked again when the app is opened anew, unless a person keeps them unlocked in that browser | `apps/web/src/encryption/vault.ts` |
| 20 messages a minute for each sender | `packages/core/src/domains/community/service.rs` |
| Bills are due on day 10, without a late fee, with a reminder 2 days before. Administrators change all three | `packages/core/src/domains/billing/entities.rs` |
| A due date is never in the past: bills issued after this month's due day are due next month | `packages/core/src/domains/billing/entities.rs` |
| One reminder a day by hand for each bill, and at most five extra charges | `packages/core/src/domains/billing/service.rs` |
| Bookings need no approval. The committee manages the slots | `packages/core/src/domains/amenity/service.rs` |
| Slots last at most 24 hours and are published at most a year ahead | `packages/core/src/domains/amenity/entities.rs` |
