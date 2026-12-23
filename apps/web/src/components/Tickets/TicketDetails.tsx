import type {
  TicketDetailsResponse,
  TicketResponse,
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
import { Assignment } from "@web/components/Tickets/Assignment";
import { CATEGORIES, isFinished, STATUSES } from "@web/components/Tickets/status";
import { formatMoment } from "@web/format";
import { useAction } from "@web/hooks/useAction";
import { useRemote } from "@web/hooks/useRemote";
import { touch, useLive } from "@web/live/events";
import { type Session, useSession } from "@web/session/context";
import { type FC, useState } from "react";

/** The committee chooses any state. Whoever has the ticket leaves closing it to them. */
const statusOptions = (isOnCommittee: boolean) =>
  (Object.keys(STATUSES) as TicketStatus[])
    .filter((value) => isOnCommittee || value !== "closed")
    .map((value) => ({ value, label: STATUSES[value].label }));

function worksOn(ticket: TicketResponse, { isOnCommittee, isMaintenance, user }: Session): boolean {
  return isOnCommittee || (isMaintenance && ticket.assigneeId === user.id);
}

/** What an update did, a line for each change. */
function changes(update: TicketUpdateResponse): string[] {
  const lines: string[] = [];
  if (update.status) {
    lines.push(STATUSES[update.status].label);
  }
  if (update.urgent !== null) {
    lines.push(update.urgent ? "Marked as Urgent" : "No Longer Urgent");
  }
  if (update.reassigned) {
    const somebody = update.assigneeName ?? "Somebody";
    lines.push(update.assigneeId ? `Assigned to ${somebody}` : "Assigned to Nobody");
  }
  return lines;
}

const Update: FC<{ update: TicketUpdateResponse; isMine: boolean }> = ({ update, isMine }) => {
  const author = isMine ? "You" : (update.authorName ?? "Former Neighbor");
  return (
    <li className="border-l-2 border-line pl-3">
      <p className="text-xs text-muted">
        {author}
        {update.helpDesk && !isMine && ", Help Desk"}, {formatMoment(update.createdAt)}
      </p>
      {changes(update).map((line) => (
        <p key={line} className="font-medium">
          {line}
        </p>
      ))}
      {update.body && <p className="break-words whitespace-pre-wrap">{update.body}</p>}
    </li>
  );
};

/** The help desk chooses a state. The author closes the ticket, or opens it again. */
const Reply: FC<{ details: TicketDetailsResponse }> = ({ details: { ticket } }) => {
  const session = useSession();
  const isWorker = worksOn(ticket, session);
  const isDone = isFinished(ticket.status);
  const [body, setBody] = useState("");
  const [status, setStatus] = useState(ticket.status);
  const { isRunning, error, run } = useAction();

  const send = async (next?: TicketStatus) => {
    const written = body.trim();
    const isSent = await run(() =>
      updateTicket(ticket.id, { body: written || undefined, status: next })
    );
    if (isSent) {
      setBody("");
    }
    touch("tickets");
  };

  return (
    <form
      className="flex flex-col gap-3"
      onSubmit={(event) => {
        event.preventDefault();
        send(status === ticket.status ? undefined : status);
      }}
    >
      <TextArea
        label="Reply"
        maxLength={5000}
        value={body}
        onChange={(event) => setBody(event.target.value)}
      />
      {isWorker && (
        <Select
          label="Status"
          options={statusOptions(session.isOnCommittee)}
          value={status}
          onChange={(event) => setStatus(event.target.value as TicketStatus)}
        />
      )}
      {error && <Notice tone="error">{error}</Notice>}
      <div className="flex flex-wrap gap-2">
        <Button type="submit" disabled={isRunning || (!body.trim() && status === ticket.status)}>
          Send
        </Button>
        {isWorker && !isDone && (
          <Button
            variant="secondary"
            data-shortcut="e"
            disabled={isRunning}
            onClick={() => send("resolved")}
          >
            Mark Resolved
          </Button>
        )}
        {!isWorker && (
          <Button
            variant="secondary"
            disabled={isRunning}
            onClick={() => send(isDone ? "open" : "closed")}
          >
            {isDone ? "Open Again" : "Close Ticket"}
          </Button>
        )}
      </div>
    </form>
  );
};

export const TicketDetails: FC<{ id: string }> = ({ id }) => {
  const { user, isOnCommittee } = useSession();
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
              <p className="mt-1 text-xs text-muted">
                {CATEGORIES[ticket.category]}, raised by {ticket.authorName ?? "a former neighbor"}{" "}
                in {ticket.householdLabel}, {formatMoment(ticket.createdAt)}
              </p>
              <p className="mt-2 flex flex-wrap items-center gap-2 text-xs text-muted">
                <Pill tone={STATUSES[ticket.status].tone}>{STATUSES[ticket.status].label}</Pill>
                {ticket.urgent && !isFinished(ticket.status) && <Pill tone="bad">Urgent</Pill>}
                {ticket.assigneeId && !isOnCommittee && (
                  <span>{ticket.assigneeName ?? "Somebody"} takes care of it</span>
                )}
              </p>
            </div>
            {isOnCommittee && <Assignment ticket={ticket} />}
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
