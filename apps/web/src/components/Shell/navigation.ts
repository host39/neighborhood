import type { LineIconName } from "@web/components/Icon/LineIcon";
import path from "@web/routes/path";
import type { Session } from "@web/session/context";

export type Destination = {
  to: string;
  label: string;
  icon: LineIconName;
  /** On the bar at the bottom of a phone, under this shorter name. The others are in the menu. */
  tab?: string;
};

const HOME: Destination = { to: path.home, label: "Home", icon: "home", tab: "Home" };
const HELP: Destination = { to: path.help, label: "Help Desk", icon: "inbox", tab: "Help" };
const DIRECTORY: Destination = {
  to: path.directory,
  label: "Directory",
  icon: "person",
  tab: "People",
};
const POSTS: Destination = { to: path.posts, label: "Posts", icon: "post" };
const PASSES: Destination = { to: path.passes, label: "Gate Passes", icon: "gate" };
const AMENITIES: Destination = { to: path.amenities, label: "Amenities", icon: "calendar" };

/** Where a person can go. The server decides what they may do there. */
export function destinations({
  isAdministrator,
  isOnCommittee,
  isMaintenance,
  isGate,
  isResident,
}: Pick<
  Session,
  "isAdministrator" | "isOnCommittee" | "isMaintenance" | "isGate" | "isResident"
>): Destination[] {
  if (isGate) {
    return [
      { to: path.home, label: "Gate Desk", icon: "person", tab: "Desk" },
      { to: path.checkPass, label: "Check a Pass", icon: "keypad", tab: "Check" },
      { to: path.expected, label: "Expected Today", icon: "calendar", tab: "Expected" },
      { to: path.gate, label: "Gate Log", icon: "log", tab: "Log" },
    ];
  }
  if (isAdministrator) {
    return [
      HOME,
      { to: path.gate, label: "Gate", icon: "gate", tab: "Gate" },
      ...(isResident ? [{ ...PASSES, label: "My Gate Passes" }] : []),
      { to: path.households, label: "Households", icon: "homes", tab: "Homes" },
      { to: path.accounts, label: "Accounts", icon: "people" },
      { to: path.bills, label: "Billing", icon: "bill" },
      AMENITIES,
      HELP,
      DIRECTORY,
      POSTS,
    ];
  }
  if (isMaintenance && !isResident) {
    return [HELP];
  }
  return [
    HOME,
    ...(isResident ? [{ ...PASSES, tab: "Gate" }] : []),
    { to: path.bills, label: isOnCommittee ? "Billing" : "My Bills", icon: "bill" },
    { ...AMENITIES, tab: "Book" },
    ...(isOnCommittee
      ? [{ to: path.gateSettings, label: "Gate Settings", icon: "settings" } as const]
      : []),
    HELP,
    DIRECTORY,
    POSTS,
  ];
}
