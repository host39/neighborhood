import type { VisitorRequestResponse, VisitorRequestStatus } from "@neighborhood/contracts";
import { admitRequest } from "@web/api/routes/gate";
import Button from "@web/components/Button/Button";
import { Pill, type Tone } from "@web/components/Lists/Pill";
import { Row } from "@web/components/Lists/Row";
import { formatMoment, KIND_LABELS, REQUEST_LABELS } from "@web/format";
import { useAction } from "@web/hooks/useAction";
import { touch } from "@web/live/events";
import path from "@web/routes/path";
import { useSession } from "@web/session/context";
import type { FC } from "react";
import { generatePath } from "react-router-dom";

const TONES: Record<VisitorRequestStatus, Tone> = {
  pending: "waiting",
  approved: "good",
  denied: "bad",
  expired: "plain",
  admitted: "good",
};

export const RequestRow: FC<{ request: VisitorRequestResponse }> = ({ request }) => {
  const { isGate, isAdministrator } = useSession();
  const { isRunning, error, run } = useAction();
  const canAdmit = request.status === "approved" && (isGate || isAdministrator);
  return (
    <Row
      to={generatePath(path.visitor, { id: request.id })}
      title={request.visitorName}
      detail={
        error ??
        `${KIND_LABELS[request.kind]} for ${request.householdLabel}, ${formatMoment(request.createdAt)}`
      }
      end={
        <>
          <Pill tone={TONES[request.status]}>{REQUEST_LABELS[request.status]}</Pill>
          {canAdmit && (
            <Button
              disabled={isRunning}
              onClick={async () => {
                await run(() => admitRequest(request.id));
                touch("visitors");
              }}
            >
              Let In
            </Button>
          )}
        </>
      }
    />
  );
};
