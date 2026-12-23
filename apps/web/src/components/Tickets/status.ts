import type { TicketCategory, TicketStatus } from "@neighborhood/contracts";
import type { Tone } from "@web/components/Lists/Pill";

export const STATUSES: Record<TicketStatus, { label: string; tone: Tone }> = {
  open: { label: "Open", tone: "waiting" },
  in_progress: { label: "In Progress", tone: "waiting" },
  waiting: { label: "Waiting on Vendor", tone: "plain" },
  resolved: { label: "Resolved", tone: "good" },
  closed: { label: "Closed", tone: "plain" },
};

export const CATEGORIES: Record<TicketCategory, string> = {
  plumbing: "Plumbing",
  electrical: "Electrical",
  lifts: "Lifts",
  amenities: "Amenities",
  cleaning: "Cleaning",
  security: "Security",
  other: "Something Else",
};

export const CATEGORY_OPTIONS = (Object.keys(CATEGORIES) as TicketCategory[]).map((value) => ({
  value,
  label: CATEGORIES[value],
}));

export const isFinished = (status: TicketStatus) => status === "resolved" || status === "closed";
