import type { TicketStatus } from "@neighborhood/contracts";
import type { Tone } from "@web/components/Lists/Pill";

export const STATUSES: Record<TicketStatus, { label: string; tone: Tone }> = {
  open: { label: "Open", tone: "waiting" },
  in_progress: { label: "In Progress", tone: "waiting" },
  resolved: { label: "Resolved", tone: "good" },
  closed: { label: "Closed", tone: "plain" },
};
