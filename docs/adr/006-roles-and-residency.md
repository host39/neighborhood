# ADR-006: Roles and Residency

## Status

Accepted

## Context

Three kinds of people use the app. Gate staff must check visitors without reading bills or messages, residents must not reach each other's households, and people move in and out. rsauth has three roles, `administrator`, `manager` and `user`, where each contains the next.

## Decision

- **Roles are separate jobs.** `administrator` runs the community, `manager` is gate staff, and `user` is a resident. A role does not contain the others: gate staff cannot do what residents do. Administrators may also work at the gate.
- **Duties add to an ordinary account.** rsauth has no fourth role, so the table `duties` says who is on the committee and who is maintenance staff. Only administrators change it, and an administrator or somebody at the gate cannot have a duty. The guard's role is read first, so a duty never makes up for a role that rsauth took away.
- **The committee runs the community without the money and the accounts.** It manages amenities, announcements, posts and the help desk, and reads the bills. Only administrators set rates, issue bills, mark them as paid, and manage households and accounts.
- **Maintenance staff see the tickets they have**, and nothing else unless they live here too. They cannot close, hand over or rank a ticket.
- **A resident is an account in a household.** The role alone opens nothing. An administrator adds the account to one or more households, and only then do bills, amenities, neighbors and the rest answer. A new sign-up and somebody who moved out are in the same position.
- **Owner, tenant and family have the same rights.** A membership says what somebody is to the home, and whether an owner lives elsewhere. It decides who is asked about a visitor and what the log says about the answer, and opens or closes nothing. An owner who should see less is not a member.
- **Rights follow the stay.** Residents see no visitors from before they moved in. A pass stops working when the person who made it leaves the household or their account is disabled, and when the household is archived, so it never lets anybody in to the next residents.
- **The committee decides how the gate works**, with its gates and its rules. Only administrators keep the watch list, because it names people.
- **Only residents answer for a visitor.** Neither gate staff nor an administrator can approve a request in a household's name.
- **Hidden means missing.** A record of another household answers `404`, the same as one that does not exist.
- One type, `Residency` in core, answers who lives where, so the rule cannot drift between services.

## Consequences

### Positive

- Letting anybody sign up is safe: they see nothing until an administrator adds them.
- Moving out needs one step, removing the member.

### Negative

- rsauth calls gate staff `manager`, which the client has to translate.
- An administrator who lives in the community has to be added to their household like anybody else.

## Alternatives Considered

| Alternative | Why rejected |
| --- | --- |
| A role table of our own that replaces rsauth's role | A second source of truth next to rsauth's role, which its guard and administration already use |
| A resident role with approval, but no household | Every right here belongs to a household, so the role would say nothing by itself |
