import type { VisitorRequestResponse } from "@neighborhood/contracts";
import { DeskButtons } from "@web/components/Gate/DeskButtons";
import { RequestPill } from "@web/components/Gate/RequestPill";
import { Row } from "@web/components/Lists/Row";
import { formatMoment, KIND_LABELS } from "@web/format";
import { useAction } from "@web/hooks/useAction";
import path from "@web/routes/path";
import { useSession } from "@web/session/context";
import type { FC } from "react";
import { generatePath } from "react-router-dom";

export const RequestRow: FC<{ request: VisitorRequestResponse }> = ({ request }) => {
  const { isGate, isAdministrator } = useSession();
  const action = useAction();
  return (
    <Row
      to={generatePath(path.visitor, { id: request.id })}
      title={request.visitorName}
      detail={
        <>
          {action.error ??
            `${KIND_LABELS[request.kind]} for ${request.householdLabel}, ${formatMoment(request.createdAt)}`}
          {request.warning && (
            <span className="block font-medium text-danger">Watch List: {request.warning}</span>
          )}
        </>
      }
      end={
        <>
          <RequestPill request={request} />
          {(isGate || isAdministrator) && <DeskButtons request={request} action={action} />}
        </>
      }
    />
  );
};
