# Requirements

## The product

Neighborhood is a fast, self-hosted community operations app. The same service must work for the administrator who runs the community, the resident who interacts with neighbors and guests, and the person staffing the gate. It should cover a deliberately small and reliable set of workflows rather than recreating the full MyGate experience.

### Additional project details

- Use Tauri only if it meets responsiveness expectations; choose another approach if needed. Neighborhood is the independently hosted product, not the private NBhood client.

## Administration and resident services

- An administrator registers households and their square footage, sets a monthly maintenance rate per square foot, and issues bills to households. The amount should be understandable from the rate and recorded area. Residents can reach the help desk by opening a ticket. Payment processing and a full accounting system were not specified.
- The administrator adds amenities that residents can reserve. A resident should be able to tell whether a reservation was made; capacity and timing rules can be defined with the community before implementation.

### Additional project details

- Admin: add households and square footage, set monthly maintenance rate per square foot, issue bills, add amenities, and publish community posts. Residents can book amenities and open help-desk tickets.

## At the gate

- A resident creates a pass in advance for someone coming to visit, or a recurring pass for regular help. The visitor presents it and the gate staff can determine whether entry is allowed. Support the common guest, delivery, cab and recurring-visitor cases without requiring a new workflow for each.
- For a visitor without a pass, gate staff record the relevant details, including name and photo where applicable, and send an approval request. The resident approves or denies; gate staff can see the result. Pending, approved and denied cannot be indistinguishable while someone waits at the gate.

### Additional project details

- Gate: support guests, cabs, deliveries and recurring help. Allow pre-generated passes that can be presented at entry and recurring passes for regular visitors. In the on-demand flow, gate staff capture name/photo, send an approval request, and admit or decline based on the resident’s decision.

## Neighbors, posts and attention

- Residents can find neighbors in a directory and message them. Messages are on by default with the ability to opt out or block a person. Calls are off by default and can be enabled. Blocking must have a visible effect, not simply hide messages the sender can keep delivering.
- Show community and resident posts when people open the app. Notifications for administrator posts are on by default; notifications for other residents are off unless the user opts in for a specific person. Do not push every neighbor's post to every household.

### Additional project details

- Social: resident directory and neighbor messaging, with blocking and opt-out. Calls off by default; allow enabling them. Messages on by default; allow disabling or blocking. Show resident posts in the app without notifying everyone. Administrator posts notify by default; resident-post notifications default off and can be enabled per resident from the directory.

## What to validate

Run a billing cycle for two differently sized households, make a resident reservation, and test prepaid and on-demand gate entry. Verify the default notification and contact controls on a new account. Judge the client by how quickly these ordinary actions can be completed, not by its framework.
