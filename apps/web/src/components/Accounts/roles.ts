import type { Duty, Role } from "@neighborhood/contracts";
import type { UserRole } from "@rsauth/contracts";
import { updatePerson } from "@web/api/routes/accounts";
import { assignDuty, endDuty } from "@web/api/routes/team";

/** What the roles of RSAuth and the duties mean here (`docs/adr/006-roles-and-residency.md`). */
export const ROLES: { value: Role; label: string }[] = [
  { value: "resident", label: "Resident" },
  { value: "committee", label: "Committee Member" },
  { value: "maintenance", label: "Maintenance Staff" },
  { value: "gate", label: "Gate Staff" },
  { value: "administrator", label: "Administrator" },
];

export const roleLabel = (role: Role) => ROLES.find(({ value }) => value === role)?.label;

/** The role an account has at RSAuth. A duty belongs to an ordinary account. */
export function accountRole(role: Role): UserRole {
  switch (role) {
    case "administrator":
      return "administrator";
    case "gate":
      return "manager";
    default:
      return "user";
  }
}

const ROLE_OF: Record<UserRole, Role> = {
  administrator: "administrator",
  manager: "gate",
  user: "resident",
};

export const roleOf = (role: UserRole, duty?: Role): Role =>
  role === "user" && duty ? duty : ROLE_OF[role];

export const dutyOf = (role: Role): Duty | undefined =>
  role === "committee" || role === "maintenance" ? role : undefined;

/** Moves somebody to another role. A duty ends before the account becomes more than ordinary. */
export async function changeRole(userId: string, from: Role, to: Role): Promise<void> {
  const duty = dutyOf(to);
  if (dutyOf(from) && !duty) {
    await endDuty(userId);
  }
  if (accountRole(from) !== accountRole(to)) {
    await updatePerson(userId, { role: accountRole(to) });
  }
  if (duty) {
    await assignDuty(userId, duty);
  }
}
