import type { TicketResponse } from "@neighborhood/contracts";
import { Pill } from "@web/components/Lists/Pill";
import { Row } from "@web/components/Lists/Row";
import { CATEGORIES, isFinished, STATUSES } from "@web/components/Tickets/status";
import { formatMoment } from "@web/format";
import path from "@web/routes/path";
import type { FC } from "react";
import { generatePath } from "react-router-dom";

export const TicketRow: FC<{ ticket: TicketResponse; isSelected?: boolean }> = ({
  ticket,
  isSelected,
}) => (
  <Row
    to={generatePath(path.ticket, { id: ticket.id })}
    isSelected={isSelected}
    title={ticket.title}
    detail={`${ticket.householdLabel}, ${CATEGORIES[ticket.category]}, ${formatMoment(ticket.updatedAt)}`}
    end={
      <>
        {ticket.urgent && !isFinished(ticket.status) && <Pill tone="bad">Urgent</Pill>}
        <Pill tone={STATUSES[ticket.status].tone}>{STATUSES[ticket.status].label}</Pill>
      </>
    }
  />
);
