import type { ExpectedVisitorResponse } from "@neighborhood/contracts";
import { refusal } from "@web/api/client";
import { admitPass } from "@web/api/routes/gate";
import Button from "@web/components/Button/Button";
import { Pill } from "@web/components/Lists/Pill";
import { Row } from "@web/components/Lists/Row";
import {
  formatParty,
  formatSpan,
  formatTime,
  formatWeekly,
  KIND_LABELS,
  REFUSAL_LABELS,
} from "@web/format";
import { useAction } from "@web/hooks/useAction";
import { touch } from "@web/live/events";
import type { FC } from "react";

type ExpectedRowProps = {
  visitor: ExpectedVisitorResponse;
  gateId?: string;
};

/** Somebody with a pass for today, who can come in without the code. */
export const ExpectedRow: FC<ExpectedRowProps> = ({ visitor, gateId }) => {
  const { pass, arrivedAt, warning } = visitor;
  const { isRunning, error, run } = useAction();
  const facts = [
    `${KIND_LABELS[pass.kind]} for ${pass.householdLabel}`,
    pass.vehicle,
    pass.weekly ? formatWeekly(pass.weekly) : formatSpan(pass.validFrom, pass.validUntil),
  ];
  const letIn = async () => {
    const answer = await admitPass({ passId: pass.id, gateId });
    if (answer.refusal) {
      throw refusal(REFUSAL_LABELS[answer.refusal], "PASS_REFUSED");
    }
  };
  return (
    <Row
      title={formatParty(pass.visitorName, pass.people)}
      detail={
        <>
          {error ?? facts.filter(Boolean).join(", ")}
          {warning && <span className="block font-medium text-danger">Watch List: {warning}</span>}
        </>
      }
      end={
        <>
          {arrivedAt && <Pill tone="good">Arrived {formatTime(arrivedAt)}</Pill>}
          {(pass.weekly || !arrivedAt) && (
            <Button
              variant="secondary"
              disabled={isRunning}
              onClick={async () => {
                await run(letIn);
                touch("visitors");
              }}
            >
              Let In
              <span className="sr-only"> {pass.visitorName}</span>
            </Button>
          )}
        </>
      }
    />
  );
};
