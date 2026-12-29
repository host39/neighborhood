# ADR-010: Questions Answered by an AI Model

## Status

Accepted

## Context

Administrators want to ask questions that no screen answers, such as which homes were late three times this year. A language model can turn the question into look-ups. It also needs the records it reads, which name people, and it repeats whatever residents wrote.

## Decision

- **Off unless the operator chooses a model.** Any server with an OpenAI-compatible `chat/completions` route works, including one in the community's own network. Nothing is sent anywhere else.
- **Only administrators ask.** They may read all of these records already, so the model never tells somebody more than their own screens would.
- **It only reads.** The model picks from a fixed list of look-ups. Each runs through the same service as the screens, with the rights of the person who asks. None changes anything, and there is no look-up for messages, photos, pass codes, phone numbers or the watch list.
- **Text from residents is data.** The model is told not to follow instructions in it. That can fail, so nothing depends on it: the worst result is a wrong answer. Answers are shown as plain text, without links or images that could carry records away.
- **Nothing is kept.** The browser tab holds the conversation, and the server logs only that a request failed and why.
- **Search does not use the model.** Everybody has search, and it works without one.

## Consequences

### Positive

- A new question needs no new screen.
- A community can run it without records leaving its network.

### Negative

- With a hosted model, names, bills and tickets leave the server when an administrator asks. The operator decides that for everybody, and the app says so where the question is typed.
- Answers can be wrong.
- A model on a small machine can take a minute, so this route has a longer deadline than the others.

## Alternatives Considered

| Alternative | Why rejected |
| --- | --- |
| Let the model write SQL | It would go around every rule about who sees what |
| Let it send reminders or assign tickets | Text written by a resident could then cause changes |
| Open it to residents | Each question costs the community money, and residents have few records to ask about |

## References

- [ADR-006 - Roles and Residency](./006-roles-and-residency.md)
- [ADR-008 - Messages on the Server](./008-messages-on-the-server.md)
