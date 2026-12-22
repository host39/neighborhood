# ADR-006: Roles and Residency

## Status

Accepted

## Context

Three kinds of people use the app. Gate staff must check visitors without reading bills or messages, residents must not reach each other's households, and people move in and out. rsauth has three roles, `administrator`, `manager` and `user`, where each contains the next.

## Decision

- **Roles are separate jobs.** `administrator` runs the community, `manager` is gate staff, and `user` is a resident. A role does not contain the others: gate staff cannot do what residents do. Administrators may also work at the gate.
- **A resident is an account in a household.** The role alone opens nothing. An administrator adds the account to one or more households, and only then do bills, amenities, neighbors and the rest answer. A new sign-up and somebody who moved out are in the same position.
- **Rights follow the stay.** Residents see no visitors from before they moved in. A pass stops working when the person who made it leaves the household or their account is disabled, and when the household is archived, so it never lets anybody in to the next residents.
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
| A role table of our own | A second source of truth next to rsauth's role, which its guard and administration already use |
| A resident role with approval, but no household | Every right here belongs to a household, so the role would say nothing by itself |
