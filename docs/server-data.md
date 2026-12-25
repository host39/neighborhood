# Data on the Server

What a Neighborhood server stores, field by field, and what is encrypted end to end. This page follows the schema and the code as of December 2026. Accounts, sessions and keys are in [RSAuth's page](https://github.com/atb00ker/rsauth/blob/main/docs/server-data.md).

Messages between neighbors are always encrypted ([ADR-008](./adr/008-encrypted-messages.md)). Everything else is readable for the server, because the administrators, the help desk and the gate work with it. Everything, photos included, is in PostgreSQL.

## Encrypted End to End

| Data | Encrypted | Readable |
| --- | --- | --- |
| `messages` | The text, with the id, sender and recipient sealed in | Sender, recipient, when it was sent and read, the key group, the key id, and the length in steps of 256 bytes |

## Readable for the Server

| Data | Fields | Who has to read it |
| --- | --- | --- |
| Homes and people | Label and area of the home, who lives there as owner, tenant or family, who lives elsewhere, duties | Administrators, the gate |
| Bills | Amounts, late fees, charges, due and paid dates, method, reason for voiding | Administrators, the household |
| Amenities and reservations | Slots, and which home reserved what | The community |
| Tickets and their updates | Title, text, category, urgency, status, author, assignee | The help desk |
| Passes | Name of the visitor, vehicle, code, times, days, number of people | The gate |
| Visitor requests | Name, phone number, note, photo, who answered and how | The household, the gate |
| Visits | Name, home, gate, arrival and leaving, who let them in | The gate, administrators |
| Watch list | Name, phone number, reason | The gate |
| Contact settings | Phone number, and what a person wants to receive | Neighbors, if the person allows it |
| Neighbor ties | Who follows or blocks whom | The server, to apply it |
| Posts and announcements | Title, text, author | Everybody |
| Notifications | Kind, subject and times, no text | The person |
| Push subscriptions | Address of the push service, keys, and the session | The server, to send |

Visitors have no account and did not agree to anything. Their names, phone numbers and photos are the most sensitive readable data here.

## Where End-to-End Encryption Does Not Apply

| Case | Why |
| --- | --- |
| Everything for the community | It is written for people other than its author, and those change with their duties |
| The gate | It has to check a pass code that somebody says or shows |
| Bills and reminders | The server calculates and sends them |
| Reported messages | The reader copies the text into a ticket by choice |
| The [assistant](./adr/010-assistant.md) for administrators | The model reads names, bills and tickets that it looks up. It is off unless the operator chooses a model. It never gets messages, photos, pass codes, phone numbers or the watch list, and nothing is stored |
| Sign-in and administration | The server does these before anybody unlocks |

## How Long It Stays

| Data | Until |
| --- | --- |
| Visits, visitor requests with their photos, ended passes | `VISITOR_RETENTION_DAYS`, 90 by default |
| Notifications | 90 days |
| Push subscriptions | The session ends |
| Messages | One of the two accounts is deleted |
| Bills, tickets, posts, watch list | Somebody removes them, or no limit |

Backups keep what they had on their day. The request log has the method, path, status and duration of each request, never a body or query.

## Differences From the Design

None found.
