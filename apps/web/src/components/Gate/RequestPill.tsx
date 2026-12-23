import type { VisitorRequestResponse, VisitorRequestStatus } from "@neighborhood/contracts";
import { Pill, type Tone } from "@web/components/Lists/Pill";
import { formatWait, requestLabel } from "@web/format";
import { SECOND_MS, useTicks } from "@web/hooks/useTicks";
import type { FC } from "react";

const TONES: Record<VisitorRequestStatus, Tone> = {
  pending: "waiting",
  approved: "good",
  left_at_gate: "good",
  denied: "bad",
  expired: "plain",
  admitted: "good",
};

/** Where a request stands. While it waits, for how long. */
export const RequestPill: FC<{ request: VisitorRequestResponse }> = ({ request }) => {
  const isWaiting = request.status === "pending";
  useTicks(isWaiting, SECOND_MS);
  return (
    <Pill tone={TONES[request.status]}>
      {requestLabel(request)}
      {isWaiting && <span className="tabular-nums"> {formatWait(request.createdAt)}</span>}
    </Pill>
  );
};
