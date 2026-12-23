// How records read on the screen, in the language and the time zone of the device.

import type {
  PassRefusal,
  PassResponse,
  Relation,
  VisitorKind,
  VisitorRequestResponse,
  VisitorRequestStatus,
  Weekday,
  WeeklyHours,
} from "@neighborhood/contracts";

export const KIND_LABELS: Record<VisitorKind, string> = {
  guest: "Guest",
  delivery: "Delivery",
  cab: "Cab",
  help: "Daily Help",
};

export const RELATION_LABELS: Record<Relation, string> = {
  owner: "Owner",
  tenant: "Tenant",
  family: "Family",
};

export const REQUEST_LABELS: Record<VisitorRequestStatus, string> = {
  pending: "Waiting",
  approved: "Approved",
  left_at_gate: "Left at Gate",
  denied: "Denied",
  expired: "No Answer in Time",
  admitted: "Came In",
};

export const REFUSAL_LABELS: Record<PassRefusal, string> = {
  unknown: "No pass has this code.",
  revoked: "This pass was cancelled.",
  too_early: "This pass does not work yet.",
  expired: "This pass has expired.",
  outside_hours: "This pass does not work at this time.",
  used: "This pass was used already.",
};

export const WEEKDAYS: { value: Weekday; label: string }[] = [
  { value: "monday", label: "Mon" },
  { value: "tuesday", label: "Tue" },
  { value: "wednesday", label: "Wed" },
  { value: "thursday", label: "Thu" },
  { value: "friday", label: "Fri" },
  { value: "saturday", label: "Sat" },
  { value: "sunday", label: "Sun" },
];

/** `Approved by Tenant`, for an answer of the household. */
export function requestLabel({
  status,
  answeredAs,
}: Pick<VisitorRequestResponse, "status" | "answeredAs">): string {
  const label = REQUEST_LABELS[status];
  return answeredAs && (status === "approved" || status === "denied")
    ? `${label} by ${RELATION_LABELS[answeredAs]}`
    : label;
}

/** `Meera and 2 More`. */
export const formatParty = (name: string, people: number) =>
  people > 1 ? `${name} and ${people - 1} More` : name;

/** How long ago `at` was, as `1:48`. */
export function formatWait(at: string, now = Date.now()): string {
  const seconds = Math.max(0, Math.floor((now - new Date(at).getTime()) / 1000));
  return `${Math.floor(seconds / 60)}:${String(seconds % 60).padStart(2, "0")}`;
}

const DAY_MS = 86_400_000;

const clock = new Intl.DateTimeFormat(undefined, { hour: "numeric", minute: "2-digit" });
const day = new Intl.DateTimeFormat(undefined, {
  weekday: "short",
  day: "numeric",
  month: "short",
});
const oldDay = new Intl.DateTimeFormat(undefined, {
  day: "numeric",
  month: "short",
  year: "numeric",
});
const monthName = new Intl.DateTimeFormat(undefined, {
  month: "long",
  year: "numeric",
  timeZone: "UTC",
});

export const formatTime = (at: string | Date) => clock.format(new Date(at));

const dayNumber = (at: Date) => Date.UTC(at.getFullYear(), at.getMonth(), at.getDate()) / DAY_MS;

/** `Today`, `Yesterday`, `Tomorrow` or the date. */
export function formatDay(at: string | Date, now = new Date()): string {
  const date = new Date(at);
  const near: Record<number, string> = { [-1]: "Yesterday", 0: "Today", 1: "Tomorrow" };
  return (
    near[dayNumber(date) - dayNumber(now)] ??
    (date.getFullYear() === now.getFullYear() ? day : oldDay).format(date)
  );
}

export const formatMoment = (at: string | Date) => `${formatDay(at)}, ${formatTime(at)}`;

/** A day without a time, such as `2026-12-21`, which is the same day everywhere. */
export const formatDate = (date: string, now?: Date) => formatDay(`${date}T00:00`, now);

/** A span within a day names the day once. */
export function formatSpan(from: string, until: string): string {
  const isOneDay = new Date(from).toDateString() === new Date(until).toDateString();
  return `${formatMoment(from)} to ${isOneDay ? formatTime(until) : formatMoment(until)}`;
}

/** `2026-12` as `December 2026`. */
export const formatMonth = (month: string) => monthName.format(new Date(`${month}-01T00:00:00Z`));

export function currentMonth(now = new Date()): string {
  return `${now.getFullYear()}-${String(now.getMonth() + 1).padStart(2, "0")}`;
}

function digits(currency: string): number {
  const format = new Intl.NumberFormat(undefined, { style: "currency", currency });
  return format.resolvedOptions().maximumFractionDigits ?? 2;
}

/** `amount` is in the smallest unit of `currency`. */
export function formatMoney(amount: number, currency: string): string {
  const value = amount / 10 ** digits(currency);
  return new Intl.NumberFormat(undefined, { style: "currency", currency }).format(value);
}

/** `amount` as a person would type it, without the currency. */
export function moneyInput(amount: number, currency: string): string {
  const places = digits(currency);
  return (amount / 10 ** places).toFixed(amount % 10 ** places === 0 ? 0 : places);
}

/** What a person typed, in the smallest unit of `currency`. `undefined` when it is no price. */
export function parseMoney(text: string, currency: string): number | undefined {
  if (!/^[A-Z]{3}$/.test(currency) || !/^\d+([.,]\d+)?$/.test(text.trim())) {
    return undefined;
  }
  const amount = Number(text.trim().replace(",", ".")) * 10 ** digits(currency);
  const rounded = Math.round(amount);
  return rounded > 0 && Math.abs(amount - rounded) < 1e-6 ? rounded : undefined;
}

export const formatArea = (area: number) => `${area.toLocaleString()} sq ft`;

/** `Mon, Wed, 7:00 to 9:00`. */
export function formatWeekly({ days, from, to }: WeeklyHours): string {
  const names = WEEKDAYS.filter(({ value }) => days.includes(value)).map(({ label }) => label);
  const when = names.length === WEEKDAYS.length ? "Every Day" : names.join(", ");
  // Any day will do, only the hours are shown.
  const at = (time: string) => formatTime(new Date(`2000-01-01T${time}`));
  return `${when}, ${at(from)} to ${at(to)}`;
}

export type PassState = "active" | "upcoming" | "used" | "expired" | "cancelled";

/** What a resident sees of a pass. The gate asks the server. */
export function passState(pass: PassResponse, now = new Date()): PassState {
  if (pass.revokedAt) {
    return "cancelled";
  }
  if (pass.usedAt && !pass.weekly) {
    return "used";
  }
  if (new Date(pass.validUntil) <= now) {
    return "expired";
  }
  return new Date(pass.validFrom) > now ? "upcoming" : "active";
}

/** `ABCD-2345`, which is easier to read out. */
export const formatCode = (code: string) => `${code.slice(0, 4)}-${code.slice(4)}`;

export function initials(name: string): string {
  const words = name.trim().split(/\s+/);
  const letters = words.length > 1 ? [words[0], words.at(-1)] : [words[0]];
  return letters
    .map((word) => word?.[0] ?? "")
    .join("")
    .toUpperCase();
}

/** The value of an `<input type="datetime-local">`. */
export function toLocalInput(at: Date): string {
  const local = new Date(at.getTime() - at.getTimezoneOffset() * 60_000);
  return local.toISOString().slice(0, 16);
}
