# ADR-009: A Web App on Every Device

## Status

Accepted

## Context

Residents use their own phones, the administrator mostly a computer, and the gate a phone or a tablet that somebody bought cheaply. The [requirements](../product/requirements.md) ask to judge the client by how quickly ordinary actions are done, and to use Tauri only if it meets that.

A Tauri app shows the same web page in the system's web view. It can start faster, because its files are on the device, and it can reach more of the system. Every action after that waits for the same server and runs the same code.

We measured the production build with real workflows. Chromium ran at a phone's size, with the processor slowed down four times, 150 ms of delay on each request and 1.6 Mbit/s, and the community had 303 households.

| Action | Time |
| --- | --- |
| First visit ever until the home page shows its records | 2.1 s |
| Every later start | 1.2 s |
| Open another page | 0.1 to 0.7 s |
| Create a pass | 0.4 s |
| Book an amenity | 0.9 s |
| Check a pass, then let the visitor in | 0.4 s and 0.4 s |
| The gate asks until the resident sees it | 0.6 s, and 0.8 s more for the photo |
| The resident answers until the gate sees it | 0.3 s |
| Send an encrypted message | 0.9 s |
| Unlock messages with the password | 5.6 s |

## Decision

- **Neighborhood is one web app for all three roles.** It can be installed from the browser on phones and computers, and hears of visitors by [push](./007-live-news-and-push.md) while it is closed.
- **There is no Tauri app.** The web app is fast enough, and a shell would not make an action faster.
- **Unlocking stays slow on purpose.** The time goes into turning the password into a key, which makes guessing it expensive. Whoever does not want to wait keeps messages unlocked in their own browser.
- **Lists show no photos of visitors.** Loading them held up the form of the gate on a slow connection. The alert and the page of a visitor show them.

## Consequences

### Positive

- Nothing to install, sign or update on a device, and a new version reaches everybody at once.
- One build to test.

### Negative

- On an iPhone, push only works after the app was added to the home screen.
- The app needs a connection. It says so when the server does not answer, and keeps no records for later.
- Whoever controls the web server controls the code that opens messages ([ADR-008](./008-encrypted-messages.md)). A signed app would make a change harder to hide.
- The numbers come from a slowed-down computer, not from a real phone.

## Alternatives Considered

| Alternative | Why rejected |
| --- | --- |
| Tauri for Android, iOS and computers | May save up to a second at the start and nothing after that, for a build, a signature and an update path on each system |
| Native apps | Three clients for the same small set of screens |
