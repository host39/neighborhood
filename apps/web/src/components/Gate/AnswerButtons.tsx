import type { VisitorAnswer, VisitorRequestResponse } from "@neighborhood/contracts";
import { decideRequest } from "@web/api/routes/gate";
import { fetchGateRules } from "@web/api/routes/gate-desk";
import Button from "@web/components/Button/Button";
import { Notice } from "@web/components/Notice/Notice";
import { useAction } from "@web/hooks/useAction";
import { useRemote } from "@web/hooks/useRemote";
import { touch } from "@web/live/events";
import type { FC } from "react";

/** What somebody of the household can say about a visitor who waits. */
export const AnswerButtons: FC<{ request: VisitorRequestResponse }> = ({ request }) => {
  const isDelivery = request.kind === "delivery";
  const { data: rules } = useRemote(isDelivery ? "rules" : undefined, fetchGateRules);
  const { isRunning, error, run } = useAction();
  const decide = async (answer: VisitorAnswer) => {
    await run(() => decideRequest(request.id, answer));
    touch("visitors");
  };
  return (
    <div className="flex flex-col gap-3 max-sm:w-full">
      <div className="flex flex-wrap gap-2 max-sm:*:flex-1">
        <Button variant="secondary" disabled={isRunning} onClick={() => decide("deny")}>
          Deny
        </Button>
        {rules?.leaveAtGate && (
          <Button variant="secondary" disabled={isRunning} onClick={() => decide("leave_at_gate")}>
            Leave at Gate
          </Button>
        )}
        <Button disabled={isRunning} onClick={() => decide("let_in")}>
          Let In
        </Button>
      </div>
      {error && <Notice tone="error">{error}</Notice>}
    </div>
  );
};
