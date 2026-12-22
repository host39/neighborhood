import type {
  TicketDetailsResponse,
  TicketStatus,
  TicketUpdateResponse,
} from "@neighborhood/contracts";
import { fetchTicket, updateTicket } from "@web/api/routes/tickets";
import Button from "@web/components/Button/Button";
import { Select } from "@web/components/Form/Select";
import { TextArea } from "@web/components/Form/TextArea";
import { PageTitle } from "@web/components/Layout/PageTitle";
import { Pill } from "@web/components/Lists/Pill";
import { RemoteView } from "@web/components/Lists/RemoteView";
import { Notice } from "@web/components/Notice/Notice";
import { STATUSES } from "@web/components/Tickets/status";
import { formatMoment } from "@web/format";
import { useAction } from "@web/hooks/useAction";
import { useRemote } from "@web/hooks/useRemote";
import { touch, useLive } from "@web/live/events";
import { useSession } from "@web/session/context";
import { type FC, useState } from "react";

const OPTIONS = (Object.keys(STATUSES) as TicketStatus[]).map((value) => ({
  value,
  label: STATUSES[value].label,
}));

const Update: FC<{ update: TicketUpdateResponse; isMine: boolean }> = ({ update, isMine }) => {
  const author = isMine ? "You" : update.administrator ? "Administrator" : "Resident";
  return (
    <li className="border-l-2 border-line pl-3">
      <p className="text-xs text-muted">
        {author}, {formatMoment(update.createdAt)}
      </p>
      {update.status && <p className="font-medium">{STATUSES[update.status].label}</p>}
      {update.body && <p className="break-words whitespace-pre-wrap">{update.body}</p>}
    </li>
  );
};

/** Administrators choose any state. The author closes the ticket, or opens it again. */
const Reply: FC<{ details: TicketDetailsResponse }> = ({ details: { ticket } }) => {
  const { isAdministrator } = useSession();
  const [body, setBody] = useState("");
  const [status, setStatus] = useState(ticket.status);
  const { isRunning, error, run } = useAction();
  const isFinished = ticket.status === "resolved" || ticket.status === "closed";

  const send = async (next?: TicketStatus) => {
    const written = body.trim();
    const isDone = await run(() =>
      updateTicket(ticket.id, { body: written || undefined, status: next })
    );
    if (isDone) {
      setBody("");
    }
    touch("tickets");
  };

  return (
    <form
      className="flex flex-col gap-3"
      onSubmit={(event) => {
        event.preventDefault();
        send(isAdministrator && status !== ticket.status ? status : undefined);
      }}
    >
      <TextArea
        label="Reply"
        maxLength={5000}
        value={body}
        onChange={(event) => setBody(event.target.value)}
      />
      {isAdministrator && (
        <Select
          label="State"
          options={OPTIONS}
          value={status}
          onChange={(event) => setStatus(event.target.value as TicketStatus)}
        />
      )}
      {error && <Notice tone="error">{error}</Notice>}
      <div className="flex flex-wrap gap-2">
        <Button
          type="submit"
          disabled={isRunning || (!body.trim() && (!isAdministrator || status === ticket.status))}
        >
          Send
        </Button>
        {!isAdministrator && (
          <Button
            variant="secondary"
            disabled={isRunning}
            onClick={() => send(isFinished ? "open" : "closed")}
          >
            {isFinished ? "Open Again" : "Close Ticket"}
          </Button>
        )}
      </div>
    </form>
  );
};

export const TicketDetails: FC<{ id: string }> = ({ id }) => {
  const { user } = useSession();
  const remote = useRemote(id, () => fetchTicket(id), useLive("tickets"));
  return (
    <RemoteView remote={remote}>
      {(details) => {
        const { ticket, updates } = details;
        return (
          <div className="flex flex-col gap-4">
            <PageTitle page="Ticket" />
            <div>
              <h2 className="text-xl font-semibold break-words">{ticket.title}</h2>
              <p className="mt-1 flex items-center gap-2 text-xs text-muted">
                <Pill tone={STATUSES[ticket.status].tone}>{STATUSES[ticket.status].label}</Pill>
                {ticket.householdLabel}, {formatMoment(ticket.createdAt)}
              </p>
            </div>
            <p className="card break-words whitespace-pre-wrap">{ticket.body}</p>
            {updates.length > 0 && (
              <ol className="flex flex-col gap-4">
                {updates.map((update) => (
                  <Update key={update.id} update={update} isMine={update.authorId === user.id} />
                ))}
              </ol>
            )}
            <Reply key={ticket.status} details={details} />
          </div>
        );
      }}
    </RemoteView>
  );
};
