import type { TicketResponse, UpdateTicketRequest } from "@neighborhood/contracts";
import { fetchTeam } from "@web/api/routes/team";
import { updateTicket } from "@web/api/routes/tickets";
import { Select } from "@web/components/Form/Select";
import { Notice } from "@web/components/Notice/Notice";
import { useAction } from "@web/hooks/useAction";
import { useRemote } from "@web/hooks/useRemote";
import { touch } from "@web/live/events";
import type { FC } from "react";

const URGENCY = [
  { value: "no", label: "Not Urgent" },
  { value: "yes", label: "Urgent" },
];

/** How urgent a ticket is and who has it, for the committee. A choice counts at once. */
export const Assignment: FC<{ ticket: TicketResponse }> = ({ ticket }) => {
  const { data: team = [] } = useRemote("team", fetchTeam);
  const { isRunning, error, run } = useAction();
  const people = team.map(({ userId, name, role }) => ({
    value: userId,
    label: role === "maintenance" ? `${name}, Maintenance` : name,
  }));
  // The list may still be on its way.
  if (ticket.assigneeId && !team.some(({ userId }) => userId === ticket.assigneeId)) {
    people.push({ value: ticket.assigneeId, label: ticket.assigneeName ?? "Somebody" });
  }
  const change = async (body: UpdateTicketRequest) => {
    await run(() => updateTicket(ticket.id, body));
    touch("tickets");
  };
  return (
    <>
      <div className="grid grid-cols-2 gap-3">
        <Select
          label="Urgency"
          options={URGENCY}
          disabled={isRunning}
          value={ticket.urgent ? "yes" : "no"}
          onChange={(event) => change({ urgent: event.target.value === "yes" })}
        />
        <Select
          label="Assigned To"
          data-shortcut="a"
          options={[{ value: "", label: "Nobody Yet" }, ...people]}
          disabled={isRunning}
          value={ticket.assigneeId ?? ""}
          onChange={(event) => change({ assigneeId: event.target.value || null })}
        />
      </div>
      {error && <Notice tone="error">{error}</Notice>}
    </>
  );
};
