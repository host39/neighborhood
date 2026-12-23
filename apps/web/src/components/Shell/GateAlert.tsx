import type { VisitorRequestResponse } from "@neighborhood/contracts";
import { fetchRequests } from "@web/api/routes/gate";
import { AnswerButtons } from "@web/components/Gate/AnswerButtons";
import { VisitorPhoto } from "@web/components/Gate/VisitorPhoto";
import { formatTime, KIND_LABELS } from "@web/format";
import { useRemote } from "@web/hooks/useRemote";
import { MINUTE_MS, useTicks } from "@web/hooks/useTicks";
import { useLive } from "@web/live/events";
import { useSession } from "@web/session/context";
import type { FC } from "react";

const WAITING_MAX = 20;

const Waiting: FC<{ request: VisitorRequestResponse }> = ({ request }) => {
  return (
    <li className="rounded-[10px] border-2 border-warning bg-surface p-4">
      <h2 className="mb-2 font-semibold">Somebody Is at the Gate</h2>
      <div className="flex flex-wrap items-center gap-3">
        {request.hasPhoto && <VisitorPhoto id={request.id} className="size-16" />}
        <div className="min-w-0 flex-1 basis-40">
          <p className="font-medium break-words">{request.visitorName}</p>
          <p className="text-xs text-muted">
            {KIND_LABELS[request.kind]} for {request.householdLabel},{" "}
            {formatTime(request.createdAt)}
          </p>
          {request.phone && <p className="text-xs text-muted">{request.phone}</p>}
          {request.note && <p className="mt-1 break-words">{request.note}</p>}
        </div>
        <AnswerButtons request={request} />
      </div>
    </li>
  );
};

/** Who waits at the gate for this person's answer, on every page. */
export const GateAlert: FC = () => {
  const { homes } = useSession();
  const live = useLive("visitors");
  const { data } = useRemote("waiting", (signal) => fetchRequests(true, WAITING_MAX, signal), live);
  const mine = (data?.items ?? []).filter(({ householdId }) =>
    homes.some((home) => home.id === householdId)
  );
  const minutes = useTicks(mine.length > 0, MINUTE_MS);
  // A request ends by itself after a while, which no event tells.
  const waiting = mine.filter((request) => isOpen(request, minutes));
  if (waiting.length === 0) {
    return null;
  }
  return (
    <ul aria-live="assertive" className="flex flex-col gap-3 p-4 pb-0 md:px-8 md:pt-6">
      {waiting.map((request) => (
        <Waiting key={request.id} request={request} />
      ))}
    </ul>
  );
};

const ANSWER_MS = 15 * 60_000;

/** `_minutes` makes the caller ask again. */
function isOpen({ createdAt }: VisitorRequestResponse, _minutes: number): boolean {
  return Date.now() < new Date(createdAt).getTime() + ANSWER_MS;
}
