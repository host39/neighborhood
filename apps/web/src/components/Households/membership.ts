import type { MemberResponse, SaveMemberRequest } from "@neighborhood/contracts";
import { RELATION_LABELS } from "@web/format";

/** What somebody is to a home, as one choice. */
export type Membership = "owner" | "absent" | "tenant" | "family";

const LABELS: Record<Membership, string> = {
  ...RELATION_LABELS,
  absent: "Owner, Lives Elsewhere",
};

export const MEMBERSHIPS = (["owner", "absent", "tenant", "family"] as const).map((value) => ({
  value,
  label: LABELS[value],
}));

type Belonging = Pick<MemberResponse, "relation" | "absent">;

export const membershipOf = ({ relation, absent }: Belonging): Membership =>
  absent ? "absent" : relation;

export const membershipLabel = (member: Belonging) => LABELS[membershipOf(member)];

export const toMember = (membership: Membership): SaveMemberRequest =>
  membership === "absent"
    ? { relation: "owner", absent: true }
    : { relation: membership, absent: false };
