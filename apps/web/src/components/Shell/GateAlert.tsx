import type { VisitorRequestResponse } from "@neighborhood/contracts";
import { decideRequest, fetchRequests } from "@web/api/routes/gate";
import Button from "@web/components/Button/Button";
import { VisitorPhoto } from "@web/components/Gate/VisitorPhoto";
import { Notice } from "@web/components/Notice/Notice";
import { formatTime, KIND_LABELS } from "@web/format";
import { useAction } from "@web/hooks/useAction";
import { useMinutes } from "@web/hooks/useMinutes";
import { useRemote } from "@web/hooks/useRemote";
import { touch, useLive } from "@web/live/events";
import { useSession } from "@web/session/context";
import type { FC } from "react";

const WAITING_MAX = 20;

const Waiting: FC<{ request: VisitorRequestResponse }> = ({ request }) => {
  const { isRunning, error, run } = useAction();
  const decide = async (approved: boolean) => {
    await run(() => decideRequest(request.id, approved));
    touch("visitors");
  };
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
          {request.note && <p className="mt-1 break-words">{request.note}</p>}
        </div>
        <div className="flex gap-2 max-sm:w-full max-sm:*:flex-1">
          <Button variant="secondary" disabled={isRunning} onClick={() => decide(false)}>
            Deny
          </Button>
          <Button disabled={isRunning} onClick={() => decide(true)}>
            Let In
          </Button>
        </div>
      </div>
      {error && (
        <div className="mt-3">
          <Notice tone="error">{error}</Notice>
        </div>
      )}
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
  const minutes = useMinutes(mine.length > 0);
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
