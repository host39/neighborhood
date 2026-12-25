# ADR-008: Encrypted Messages

## Status

Accepted

## Context

Neighbors write to each other, and whoever runs the community also runs the server. Nothing the server does with a message needs its text: it checks who may write to whom, counts, sorts and delivers. rsauth has a vault for the key of an account and groups of accounts that share a key ([its ADR-024](https://github.com/atb00ker/rsauth/blob/main/docs/adr/024-sharing-between-encrypted-accounts.md)).

Everything else in this app is written for somebody other than its author. Administrators answer tickets and issue bills, the gate reads passes, and posts are for everybody.

## Decision

- **The text of a message is encrypted on the sender's device and only opens on the two people's devices.** The server refuses plain text. It still knows who wrote to whom, when, whether it was read, and roughly how long it was, in steps of 256 bytes.
- **A conversation uses a group of rsauth with exactly its two people, both as managers.** Each message names its group and the key that sealed it. The server takes it only when the sender is in the group, that key is the current one, and the recipient has it too. The sender's device also checks that nobody else is in the group.
- **Writing back joins the group.** The first message only invites the neighbor. They can read it at once, and their device accepts the invitation when they write the first answer. Whoever never answers never becomes a member.
- **A group is never changed.** When one of the two has another key, or left, the next message starts a new group. Messages in the old one stay readable for whoever has its key.
- **The message's id, sender and recipient are sealed into the text.** The server can hold a message back or show it again, but cannot change it, turn it around or put it in another conversation. The reader's device checks that a message is between the two people of the conversation, and that nobody else is in its group.
- **A neighbor's first key is accepted when the conversation starts, and shown as not compared yet.** Both see the same 30 digits for each key and can compare them in person. **A changed key stops the conversation** until the person accepts it, and the app says what it can mean.
- **Without encryption set up, a person can do everything but write and receive messages.** Neighbors see that this person does not have messages set up yet. There is no plain fallback.
- **The password and a recovery key unlock the account's key.** An administrator can reset a password, but not read messages with it: the new password unlocks nothing until the person enters the recovery key once.
- **A browser remembers which accounts have messages set up**, by the username the person typed, and keeps that after signing out. When the server says otherwise, or names somebody else for the session, the app stops and says so. A device never starts a new list of accepted keys for an account that had one. Nothing in the app turns encryption off or signs its end, so no answer of the server ends it: the person decides.
- **Reporting abuse is the reader's choice.** Nobody else can read messages, so the person who got one copies it into a help desk ticket. The administrators see what the reporter shows them and nothing else. Blocking works without them.
- **The vault is always on in the server.** It is not a setting, because messages do not work without it.
- **Bills, tickets, passes, visitors and posts stay readable for the server.** The people who run the community work with them.

## Consequences

### Positive

- A copy of the database or a curious administrator shows no message.
- No cryptography of our own. `packages/vault` only puts rsauth's together, and the tests of the API use it as the web app does.

### Negative

- Whoever loses the password and the recovery key loses their messages. The account's key cannot be removed without them either, so the person needs a new account to use messages again.
- A report cannot be proven: both people hold the same key, so either could have written a text.
- Whoever controls the server can serve a changed web app, as with every web app. It can also hand out a wrong key for a first conversation, which only comparing the codes shows.
- Messages cannot be searched on the server.
- Names and usernames of neighbors, and the times of messages, are what the server says. A link for a new password also takes the username from the server.
- A browser that never saw the account cannot know that messages were set up before.
- When somebody sets messages up and the browser closes before it sent the sharing key, only that browser can finish.

## Security Review

A review in December 2026 looked at what a dishonest server can reach.

| Finding | Severity | Now |
| --- | --- | --- |
| A neighbor who works with the server could write messages in the name of another neighbor | High | A message only opens when its sender and recipient are the only people in its group |
| The server could show a real message in the conversation with somebody else | Medium | The device compares the two people with the conversation |
| The server could make a browser forget the neighbors' accepted keys, by naming another account id or saying that there are none, and then hand out keys of its own | High | The browser goes by the typed username, and refuses to start a new list for an account that had one |
| A browser that had not unlocked the messages took it for true that they were never set up | Medium | It remembers every account it saw with messages |
| With a key kept in the browser, the server could go back to an earlier vault | Low | The browser refuses it |
| The server could confirm a new recovery key and keep the vault that the earlier one opens | Low | The browser refuses that vault |
| A key kept in the browser could stay after signing out, when the server said that the person has no home | Low | Signing out always removes it |

## Alternatives Considered

| Alternative | Why rejected |
| --- | --- |
| Encryption on the server | The key is next to the data, and whoever runs the server can read everything |
| Encryption as a switch for each person | Every conversation would need both forms and a warning about which one it is |
| Asking to compare codes before the first message | Neighbors would click it away, and it would keep people from writing at all |
| One group for all conversations of a person | Everybody in it could read everything |
| Changing a group when a key changes | More steps that can fail between two devices, for the same result |
| A key for administrators to check reports | One stolen administrator account would open every conversation |
