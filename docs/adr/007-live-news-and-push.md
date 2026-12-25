# ADR-007: Live News and Push

## Status

Accepted

## Context

A visitor waits at the gate until a resident answers, for at most 15 minutes. The resident has to hear of it within seconds, with the app open or closed, and the gate has to see the answer as fast. The product is self-hosted, so it must work without an account at another company. There can be more than one server on the database.

## Decision

- **Postgres carries the news.** The statement that saves a notification or an answer also calls `pg_notify`, in the same transaction. News is heard only when the change is saved, and by every server. It holds ids, never a name.
- **Open clients read a stream.** `GET /api/events` sends server-sent events: the caller's own notifications, word of a new message without the message, and for gate staff every answer to a visitor request. A photo is sent after the request, so its notification is told a second time then. It takes the bearer token like any other route, so a browser reads it with `fetch`, because `EventSource` cannot send the header.
- **A stream may end at any time, and the lists are the truth.** The server ends every stream when it may have missed something. A client connects first, then loads its lists, and does the same after each end.
- **A stream ends with its session.** The session is checked again before each event, and every 15 seconds on a quiet stream.
- **Closed clients get Web Push.** It is an open standard that browsers speak to their maker's service and that UnifiedPush speaks to a service of one's own, such as ntfy. The server needs a key it makes itself (`server push-key`) and no account anywhere. Without the key, push is off and everything else works.
- **A push message says only that a visitor waits.** It is `{"kind":"visitor_request"}`, encrypted to the device, and is dropped when the request has run out. Nothing but a visitor request is pushed.
- **A device is told until its session ends.** Its row references the session, so signing out, a revoked session, a password changed on another device and a disabled account all remove it. The app registers the device again when somebody signs in.
- **One server sends each alert.** An `UPDATE` marks the notification and returns it to one server only. Alerts that were missed, for example while the server was down, are found again every 30 seconds while the request still waits.

## Consequences

### Positive

- No broker, no other service to run and no account to open.
- The push service learns that a device was told something, and when, but not what.

### Negative

- Each server keeps one more database connection open, outside the pool, and one HTTP connection for each open client. Streams are limited to 6 for each person, where a new one replaces the oldest, and 768 for each server.
- A connection pooler in transaction mode does not support `LISTEN`, so the server has to reach Postgres directly.
- Alerts stop when nobody opened the app for so long that the session ended, after 30 days by default (`AUTH_SESSION_TTL_DAYS`). The person has to sign in again first.
- An alert that is lost when the server stops between marking and sending is not sent again. The notification itself stays in the list.

## Alternatives Considered

| Alternative | Why rejected |
| --- | --- |
| Clients ask every few seconds | More load than a stream for a slower answer, and it drains phones |
| WebSockets | Only the server has something to say, and it needs its own sign-in and keep-alive |
| Redis or another broker | One more service to run for what Postgres already does |
| Firebase or Apple push directly | Needs an account and credentials for each app, so no self-hosted server works by itself |
| Texts or phone calls | Needs a paid service |
