import type { UserRole } from "@rsauth/contracts";

/** What the roles of RSAuth mean here (`docs/adr/006-roles-and-residency.md`). */
export const ROLES: { value: UserRole; label: string }[] = [
  { value: "user", label: "Resident" },
  { value: "manager", label: "Gate Staff" },
  { value: "administrator", label: "Administrator" },
];

export const roleLabel = (role: UserRole) => ROLES.find(({ value }) => value === role)?.label;
