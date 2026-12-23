import type { VisitResponse } from "@neighborhood/contracts";
import { leaveVisit } from "@web/api/routes/gate";
import Button from "@web/components/Button/Button";
import { Pill } from "@web/components/Lists/Pill";
import { Row } from "@web/components/Lists/Row";
import { formatMoment, formatParty, formatTime, KIND_LABELS, requestLabel } from "@web/format";
import { useAction } from "@web/hooks/useAction";
import { touch } from "@web/live/events";
import type { FC } from "react";

type VisitRowProps = {
  visit: VisitResponse;
  /** The name of the gate they came in through. */
  gate?: string;
};

export const VisitRow: FC<VisitRowProps> = ({ visit, gate }) => {
  const { isRunning, error, run } = useAction();
  const facts = [
    `${KIND_LABELS[visit.kind]} for ${visit.householdLabel}`,
    formatMoment(visit.enteredAt),
    gate,
    visit.leftAt && `Left ${formatTime(visit.leftAt)}`,
  ];
  return (
    <Row
      title={formatParty(visit.visitorName, visit.people)}
      detail={error ?? facts.filter(Boolean).join(", ")}
      end={
        <>
          <Pill tone="plain">
            {visit.passId
              ? "With a Pass"
              : requestLabel({ status: "approved", answeredAs: visit.answeredAs })}
          </Pill>
          {!visit.leftAt && (
            <Button
              variant="secondary"
              disabled={isRunning}
              onClick={async () => {
                await run(() => leaveVisit(visit.id));
                touch("visitors");
              }}
            >
              Has Left
              <span className="sr-only">, {visit.visitorName}</span>
            </Button>
          )}
        </>
      }
    />
  );
};
