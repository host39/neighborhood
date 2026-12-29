# ADR-008: Messages on the Server

## Status

Accepted

## Context

Neighbors write to each other, and whoever runs the community also runs the server. End-to-end encryption would keep the text from them. It also asks every resident for a recovery key, loses messages with it, and needs a check of keys that few people make. This is a small app for a community that already trusts its administrators with bills, visitors and tickets.

## Decision

- **Neighborhood has no end-to-end encryption.** The server stores messages as readable text, like everything else for the community.
- **The app shows a message only to its two people.** No route gives it to administrators, the committee or the gate. Search and the [assistant](./010-assistant.md) leave messages out, the live stream only says that there is a new one, and the read-only database role cannot read the text.
- **Reporting abuse is the reader's choice.** The person who got a message copies it into a help desk ticket. Blocking works without that.
- **rsauth's vault stays off**, because nothing here uses it.

## Consequences

### Positive

- Messages work at once on every device, and a new password loses nothing.
- The web app builds without Rust.

### Negative

- Whoever can read the database or a backup can read the messages. Protect both, for example with an encrypted disk.
- A report cannot be proven from the ticket alone.

## Alternatives Considered

| Alternative | Why rejected |
| --- | --- |
| End-to-end encryption for everybody | A recovery key and lost messages for each resident, for text that rarely needs it |
| End-to-end encryption as a switch for each person | Every conversation would need both forms and a warning about which one it is |
