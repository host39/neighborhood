import type { TicketCategory, TicketStatus } from "@neighborhood/contracts";
import { fetchTickets } from "@web/api/routes/tickets";
import Button from "@web/components/Button/Button";
import { Select } from "@web/components/Form/Select";
import { LineIcon } from "@web/components/Icon/LineIcon";
import { PageHeader } from "@web/components/Layout/PageHeader";
import { PageTitle } from "@web/components/Layout/PageTitle";
import { SplitPage } from "@web/components/Layout/SplitPage";
import { ListView } from "@web/components/Lists/ListView";
import { CATEGORY_OPTIONS, STATUSES } from "@web/components/Tickets/status";
import { TicketDetails } from "@web/components/Tickets/TicketDetails";
import { TicketDialog } from "@web/components/Tickets/TicketDialog";
import { TicketRow } from "@web/components/Tickets/TicketRow";
import { useList } from "@web/hooks/useList";
import { useLive } from "@web/live/events";
import path from "@web/routes/path";
import { useSession } from "@web/session/context";
import { type FC, useState } from "react";
import { useParams } from "react-router-dom";

type Status = TicketStatus | "unresolved" | "";

const FILTERS: { value: Status; label: string }[] = [
  { value: "", label: "All" },
  { value: "unresolved", label: "Not Resolved" },
  ...(Object.keys(STATUSES) as TicketStatus[]).map((value) => ({
    value,
    label: STATUSES[value].label,
  })),
];

const HelpPage: FC = () => {
  const { id } = useParams();
  const { isResident, isOnCommittee, isMaintenance } = useSession();
  const [status, setStatus] = useState<Status>(isOnCommittee || isMaintenance ? "unresolved" : "");
  const [category, setCategory] = useState<TicketCategory | "">("");
  const [isOpening, setIsOpening] = useState(false);
  const tickets = useList(
    `tickets ${status} ${category}`,
    (wanted, signal) =>
      fetchTickets(
        { status: status || undefined, category: category || undefined },
        wanted,
        signal
      ),
    useLive("tickets")
  );
  return (
    <SplitPage back={path.help} panel={id && <TicketDetails key={id} id={id} />}>
      {!id && <PageTitle page="Help Desk" />}
      <PageHeader
        title="Help Desk"
        actions={
          isResident && (
            <Button onClick={() => setIsOpening(true)}>
              <LineIcon name="plus" className="size-4" />
              New Ticket
            </Button>
          )
        }
      />
      <div className="mb-2 grid max-w-md grid-cols-2 gap-3">
        <Select
          label="Status"
          options={FILTERS}
          value={status}
          onChange={(event) => setStatus(event.target.value as Status)}
        />
        <Select
          label="Category"
          options={[{ value: "", label: "Any" }, ...CATEGORY_OPTIONS]}
          value={category}
          onChange={(event) => setCategory(event.target.value as TicketCategory | "")}
        />
      </div>
      <ListView list={tickets} empty="No Tickets">
        {(ticket) => <TicketRow key={ticket.id} ticket={ticket} isSelected={ticket.id === id} />}
      </ListView>
      {isOpening && <TicketDialog onClose={() => setIsOpening(false)} />}
    </SplitPage>
  );
};

export default HelpPage;
