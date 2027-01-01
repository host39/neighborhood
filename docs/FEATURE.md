# Neighborhood Features

## Scope and Shared Rules

Neighborhood is a self-hosted community operations web app, installable where the browser supports it. Roles are distinct jobs. Administrators manage the instance and can work the gate. Gate staff check visitors and cannot take on resident or accounting permissions through their role. A resident must currently belong to a household. Owners, tenants and family have equal household rights; the relationship and an owner's absence can affect gate notifications. Administrators can assign Committee or Maintenance duties to ordinary accounts. Committee duties cover community operations and reading bills, and Maintenance sees only assigned tickets unless the person has a separate resident membership. Hidden objects return the same 404 as nonexistent objects. Membership controls access from its start, and a resident may belong to multiple households.

## Feature Index

| ID | Outcome | Status | Applies to |
| --- | --- | --- | --- |
| [F-001](#f-001-sign-in-and-manage-access) | Sign in and manage access | Supported | Operators, administrators and eligible users |
| [F-002](#f-002-register-households-area-and-members) | Register households, area and members | Supported | Administrators for writes, residents and eligible staff for scoped reads |
| [F-003](#f-003-assign-committee-and-maintenance-duties) | Assign committee and maintenance duties | Supported | Administrators |
| [F-004](#f-004-set-rates-and-preview-a-billing-cycle) | Set rates and preview a billing cycle | Supported | Administrators |
| [F-005](#f-005-issue-bills-track-payment-and-send-reminders) | Issue bills, track payment and send reminders | Supported | Administrators for actions, committee and households for authorized reads |
| [F-006](#f-006-publish-amenity-slots-and-reserve-a-place) | Publish amenity slots and reserve a place | Supported | Committee and administrators for publication, residents for bookings |
| [F-007](#f-007-open-assign-and-resolve-a-ticket) | Open, assign and resolve a ticket | Supported | Residents, administrators, committee and assigned maintenance |
| [F-008](#f-008-create-present-and-revoke-a-visitor-pass) | Create, present and revoke a visitor pass | Supported | Residents, gate staff and administrators in their eligible actions |
| [F-009](#f-009-ask-a-household-to-approve-a-walk-up-visitor) | Ask a household to approve a walk-up visitor | Supported | Gate staff asking and current household members responding |
| [F-010](#f-010-ring-again-and-see-gate-updates) | Ring again and see gate updates | Supported | Gate staff and authorized resident devices |
| [F-011](#f-011-operate-one-or-more-gates-and-record-departures) | Operate one or more gates and record departures | Supported | Gate staff and administrators, with committee gate configuration |
| [F-012](#f-012-browse-the-resident-directory-and-control-contact) | Browse the resident directory and control contact | Supported | Current residents |
| [F-013](#f-013-set-up-and-use-encrypted-messages) | Set up and use encrypted messages | Supported | Current residents with messaging set up and an unlocked browser |
| [F-014](#f-014-read-posts-and-tune-announcements) | Read posts and tune announcements | Supported | Residents, administrators and committee with their eligible publication rights |
| [F-015](#f-015-follow-live-notifications-and-enable-push) | Follow live notifications and enable push | Supported | Authorized web clients and operator-enabled visitor push |
| [F-016](#f-016-search-permitted-community-data) | Search permitted community data | Supported | Signed-in users with role-appropriate access |
| [F-017](#f-017-ask-a-read-only-administration-question) | Ask a read-only administration question | Supported | Administrators on instances with an operator-configured model |
| [F-018](#f-018-open-an-installed-app-and-control-data-retention) | Open an installed app and control data retention | Supported | Web users and operators |
| [F-019](#f-019-keep-a-conversation-usable-after-a-key-change) | Keep a conversation usable after a key change | Required | Residents with encrypted messages |

## Households and Community Administration

### F-001 Sign in and manage access

**Supported** for Operators, administrators and eligible users.

The operator runs the web and API with PostgreSQL and chooses the public address and sign-in methods. First setup requires the operator's setup credential. Accounts lets an administrator invite a person by username and name with a chosen role and optional household or duty, then issue a single-use password setup link with expiry. Creating the identity can succeed even if setting its optional duty or household fails; show the link and allow the administrator to correct the missing assignment. Approve or reject pending accounts, change another person’s role or password setup, disable or enable access. An account-role change can end all sessions. The account menu does not allow self-changes. Enrolling a replacement password does not unlock old messages until the person provides their recovery key. A user who signs in without a household gets no resident data or permissions until added. Changing a role or ending a duty restricts access on the next authorized request. An administrator who also lives in the community needs a household membership to take resident actions such as answering a visitor.

**Acceptance.** Sign in as a new ordinary user, then as gate staff. Neither can see a resident's bills. Give the ordinary user only one household and verify only that household's bills and visitor records become visible.

### F-002 Register households, area and members

**Supported** for Administrators for writes, residents and eligible staff for scoped reads.

Create and edit the household label and floor area measured in whole square feet. Add or remove an account as owner, tenant or family, and record that an owner lives elsewhere. Ending residency stops its future access and invalidates its passes. Archive a household to end its active use and pass grants, preserving applicable historical records for administrators. Other households' resident-only details cannot be retrieved by guessing an ID.

**Acceptance.** Move one person out and another in. A pass made by the first is refused after the move, and the new resident cannot browse visitor requests from before their membership began.

### F-003 Assign committee and maintenance duties

**Supported** for Administrators.

Assign and end the staff duties on an eligible ordinary account. Committee manages amenities, posts, ticket assignments and gate settings, and can view bills. Administrators retain issuing bills, payment state, households, accounts and the watch list. Maintenance can update assigned tickets within its allowed workflow and cannot close, hand over or rank them. Duties do not take the place of an account's actual role or resident membership.

**Acceptance.** Give a nonresident a Maintenance duty and assign one ticket. They can see it without seeing an unassigned ticket, community bills or resident messages.

## Billing, Reservations and Help

### F-004 Set rates and preview a billing cycle

**Supported** for Administrators.

Set a monthly maintenance amount per square foot with a currency. A rate applies from its month until replaced by a later effective rate. Add up to five extra charges with flat or per-square-foot basis. Set terms for due day, fixed late fee and reminder lead time, with a default of day 10, no late fee and two days' notice. Choose a month and preview bill area, rate, charges and amount. Changes affect future issues and do not rewrite past issues. A late issuance rolls into the next month's due day when required to avoid a past due date.

**Acceptance.** Set a maintenance rate of 2.00 per square foot and a flat 20.00 charge. Preview 1,000- and 1,200-square-foot homes and see 2,020.00 and 2,420.00. Change the rate and verify an already issued bill keeps its original amount.

### F-005 Issue bills, track payment and send reminders

**Supported** for Administrators for actions, committee and households for authorized reads.

Issue monthly bills preserving the area, effective rate, charges and terms as snapshots. Repeating issuance does not bill a household twice. A resident can inspect their bill and current standing. An administrator can mark payment with its date/method, reverse the mark, or void an incorrect bill with a reason. These actions record bookkeeping without charging the resident electronically. An unpaid overdue bill displays its applicable fee. A manual reminder is limited to one per day per bill. An automatic reminder appears once at the configured lead time for an eligible bill.

**Acceptance.** Issue the same month twice and verify each eligible household has one bill. Mark a bill paid, reverse it, and see it return to the proper unpaid standing. A repeat manual reminder within the same day creates no second reminder.

### F-006 Publish amenity slots and reserve a place

**Supported** for Committee and administrators for publication, residents for bookings.

Create or archive an amenity with name and description. Publish non-overlapping slots with capacity from one to 1,000, at most 24 hours per slot and up to 366 days ahead, with no more than 100 slots per publication. A current household reserves one place without approval until the slot starts or is full. Duplicate or concurrent actions cannot overbook or take two places for the same household. Cancel a reservation to make a place available. Withdrawing a slot cancels its bookings and notifies the affected residents. Archived amenities are hidden from residents.

**Acceptance.** With one slot remaining, submit from two households concurrently. Exactly one succeeds. Withdraw the slot and verify the winning reservation is canceled and its household is notified.

### F-007 Open, assign and resolve a ticket

**Supported** for Residents, administrators, committee and assigned maintenance.

Create a help request with a title up to 120 characters and text up to 5,000, a Plumbing, Electrical, Lifts, Amenities, Cleaning, Security or Other category and an urgency choice. The states are Open, In Progress, Waiting, Resolved and Closed. The author, committee, administrators and eligible assignee can see and reply according to role. Committee or administrators assign and rank. Assigned maintenance can progress a case to Resolved but cannot close, reassign or rank it. An author can close a nonclosed case or reopen only a Resolved or Closed case. New or reopened tickets notify administrators and committee by default, except that an administrator does not receive a notification for their own ticket. Users can mute this preference.

**Acceptance.** Open a plumbing ticket and assign it to Maintenance. A different resident receives 404, the assigned worker sees it, and only an eligible reviewer can change assignment or set its resolved state.

## Run the Gate

### F-008 Create, present and revoke a visitor pass

**Supported** for Residents, gate staff and administrators in their eligible actions.

Residents choose a household and a Guest, Delivery, Cab or regular visitor workflow. A pass can carry visitor identity and vehicle details, valid times and a number of people up to 20. A single pass lasts at most 30 days and admits one visit; a recurring pass supports selected weekdays and hours within up to one year. Share an eight-character code or its QR display. Gate staff check a code without admitting, then use it to admit once or within its authorized recurring window. Expired, revoked, used, out-of-hours, former resident or archived-home cases are distinguishable. Camera scanning is optional because gate staff can enter the code. The check result belongs to the exact submitted code.

**Acceptance.** Make a single pass, scan and admit it. A second admission fails as already used. A recurring pass for weekdays can admit on an eligible day and is refused outside its hours.

### F-009 Ask a household to approve a walk-up visitor

**Supported** for Gate staff asking and current household members responding.

Record visitor kind, name, optional phone/note and eligible photo, then send the request to the selected household. A visitor's name limit is 80 characters, note 500 characters and photo 2 MiB of validated image data. A household with nobody eligible cannot be asked. The first authorized household reply wins even when two residents answer concurrently. Distinguish Pending, Approved, Leave at Gate, Denied, Expired and Admitted. Leave at Gate applies to an eligible delivery if community settings permit. A pending request expires after 15 minutes; an approval can be used for 60 minutes. Display how the responder relates to the home. Residents of a different household receive no request or photo access.

**Acceptance.** Send a delivery request and have two household members approve and deny simultaneously. The gate sees one final decision. A second household cannot open the request or its photo.

### F-010 Ring again and see gate updates

**Supported** for Gate staff and authorized resident devices.

After no answer, gate staff can ring every device of everybody who was initially asked. The first retry is after two minutes by default, adjustable by committee from one to ten minutes, and additional attempts wait at least one minute. Committee rules determine whether owners living elsewhere receive requests and whether deliveries can remain at the gate. The gate and household screens update promptly when an eligible reply arrives via the authenticated event stream. An expired or resolved request cannot be made pending again by ringing.

**Acceptance.** Ring before the configured delay and see the action refused. Ring at the allowed time and see the pending request on each eligible device; answer once and verify the gate updates.

### F-011 Operate one or more gates and record departures

**Supported** for Gate staff and administrators, with committee gate configuration.

Configure multiple gates and select the one assigned to a staff device. Only open gates can admit. The gate desk lists Expected Today passes without their codes and can admit an eligible person from the list, track entries and departures and show who's inside. The log names the gate. Marking departure ends an inside visit; a record over 24 hours old no longer counts as inside. Administrators maintain a watch list by name or phone and reason. A matching identity warns the gate without automatically denying entry, and the watch list stays out of resident screens.

**Acceptance.** Admit an expected guest at North Gate, see their visit counted inside, then record departure. A matching watch-list name adds a staff-only warning without preventing a valid admission.

## Neighbors and Community Attention

### F-012 Browse the resident directory and control contact

**Supported** for Current residents.

Find neighbors and their available contact data. Messaging is enabled by default; opt out or block a neighbor to refuse delivery for that relationship. Blocking works both ways for messages and suppresses relevant social content. Calls are off by default; enabling calls shares the configured phone number with eligible neighbors. There is no in-app audio calling. Follow or unfollow a specific neighbor to change post alerts.

**Acceptance.** Open a new resident's directory settings. Messages is on and calls is off. Block a neighbor then attempt a message in each direction. Both attempts are refused even if an old conversation exists.

### F-013 Set up and use encrypted messages

**Supported** for Current residents with messaging set up and an unlocked browser.

Send only encrypted text between two current neighbors. Set up the vault and keep a recovery key; unlock with the password or recovery. An administrator resetting login cannot unlock messages. A person without message setup remains able to use other resident functions; messaging is unavailable to them until they set it up. A browser locks messages on reopening unless the user elects to keep them unlocked, and sign-out drops its remembered unlock. Each conversation has exactly the two participants and keeps incompatible keys in separate groups. The recipient can read a first message and joins its group when replying. The first key is accepted and shown as not compared; participants can compare the 30 digits in person. A changed key currently stops sending until explicitly accepted. Keep sender/recipient, read status, times and length rounded in blocks of 256 bytes visible to the server, while hiding message text. List direct conversations and mark messages read. The sender limit is 20 messages per minute; an encrypted message is capped at 16,384 bytes. A recipient who wants to report abuse can choose text to copy into a ticket; the help desk reads only the submitted text.

**Acceptance.** Send a first message between residents, verify it can be read in the correct conversation and reply once. Change a contact's key and check that the next write waits for the user's decision. After sign-out the remembered unlock no longer opens the conversation.

### F-014 Read posts and tune announcements

**Supported** for Residents, administrators and committee with their eligible publication rights.

Show community announcements and published resident posts in the feed. Authors can publish a post with a title up to 120 characters and text up to 5,000. Administrators and committee can publish announcements, which is their default unless they choose an ordinary post. The author or committee moderation can delete a post. Announcements notify by default; a resident post notifies a person only when they follow the author. A block prevents that neighbor's posts from reaching the reader's feed. Announcements and resident posts are visible in the app whether the relevant notifications are enabled, subject to membership and block rules.

**Acceptance.** Publish an announcement and an ordinary resident post. A default account receives the announcement notification and no notification for the ordinary post. Follow the author and verify the next ordinary post produces a notice.

### F-015 Follow live notifications and enable push

**Supported** for Authorized web clients and operator-enabled visitor push.

Inbox notifications are account-scoped and kept 90 days. Mark one notification or all as read. The event stream carries IDs, with visitor decisions for staff and receipt of new messages without message text. On stream interruption, connect again and reload authoritative lists. Sessions are rechecked before each event and every 15 seconds when quiet. Limits are six streams per user and 768 per server, and a new stream replaces the oldest at the account limit. The push recovery check scans every 30 seconds while a request is pending; an alert lost between marking and delivery may not be retried, and the notification remains visible in the app. With an operator-generated push key, closed clients receive an expiring visitor-request notice with no names, photos, phone numbers or other details. Register up to ten devices per person, tied to active sessions. A session ending removes its devices; no configured push key leaves open events and lists working.

**Acceptance.** Receive a visitor request with the app closed on a registered device. The notification has no visitor details. Revoke the session and verify later requests no longer reach that registration.

## Find and Operate the Service

### F-016 Search permitted community data

**Supported** for Signed-in users with role-appropriate access.

Search across community records through the same permission boundaries used by each page, with up to five results per kind. Encrypted messages stay outside search. Keyboard shortcuts show the actions available to the current role; press question mark for the list. Search uses no AI provider and is available when the optional Assistant is off.

**Acceptance.** Search a household label and ticket phrase as a resident and a gate worker. Results contain only the permitted roles' records. A distinctive phrase that appears solely in a private message has no search hit.

### F-017 Ask a read-only administration question

**Supported** for Administrators on instances with an operator-configured model.

Ask questions through a configured OpenAI-compatible service. The assistant looks up only records the administrator can see and runs at most eight rounds in two minutes. It excludes encrypted messages, photos, pass codes, phone numbers and the watch list. It cannot change bills, tickets or passes. Resident text remains data. Show the answer as plain text and keep conversation history in the browser tab. The operator's model address determines where the selected context is sent.

**Acceptance.** Ask which homes were late this year and receive a result if the configured model is available. Ask the assistant to void a bill and verify no bill changes. A resident cannot use the endpoint.

### F-018 Open an installed app and control data retention

**Supported** for Web users and operators.

The standalone installed shell opens offline and shows that the server cannot be reached with a retry action. Community records are fetched on reconnect; the service worker caches build assets, not signed-in API responses. Offer a reload when a new release is ready without discarding an unsaved draft automatically. Visits, visitor requests/photos and ended passes use a configurable retention default of 90 days. The current database contains readable visitor, contact and ticket fields, restricted through authorized service workflows and database access. Account names are protected through the authentication provider, and only neighbor message text is end-to-end encrypted. Bills, tickets, posts and watch-list entries can remain until removed. Backups retain the data present when taken. Messages disappear when either account is deleted. Push registrations expire with their sessions. The operator can back up the installation with PostgreSQL and its separate application secrets.

**Acceptance.** Return to the installed app offline and see neither another person's record nor a playable gate photo cache. Reconnect and retry to load authorized data. Let a visitor record pass its retention threshold and verify that the record and photo disappear.

## Approved Follow-up Outcomes

### F-019 Keep a conversation usable after a key change

**Required** for Residents with encrypted messages.

Accept a changed neighbor key by default, show a notice and show the key as uncompared. Let someone compare codes manually where they want stronger assurance. Offer Stop Sharing When a Key Changes for users who want the conversation to wait for comparison. Keep the existing first-contact review indication and old readable history.

**Acceptance.** With the new default, replace a neighbor's key and verify writing continues with a visible notice. With the stricter setting enabled, verify writing pauses until comparison is complete.

## Open Questions

- F-019 reflects the owner decision and the current reachable encrypted implementation. The open proposal to remove end-to-end encryption was not accepted as current behavior. Does the strict key-change preference require a newer provider contract?
- What are the approved administrative audit scope, second-factor policy and API image signing requirements? The existing optional hardening issue asks the owner to decide.
- Calls inside the app, money movement and full accounting remain outside the current scope. What measured scale, responsiveness and real-device gate/push conditions are release acceptance requirements?
