import type { VisitorRequestResponse } from "@neighborhood/contracts";
import { admitRequest, ringAgain } from "@web/api/routes/gate";
import Button from "@web/components/Button/Button";
import { LineIcon } from "@web/components/Icon/LineIcon";
import type { Action } from "@web/hooks/useAction";
import { SECOND_MS, useTicks } from "@web/hooks/useTicks";
import { touch } from "@web/live/events";
import type { FC } from "react";

/** `_ticks` makes the caller ask again. */
const canRing = ({ ringFrom }: VisitorRequestResponse, _ticks: number) =>
  ringFrom !== null && Date.now() >= new Date(ringFrom).getTime();

type DeskButtonsProps = {
  request: VisitorRequestResponse;
  action: Action;
};

/** What the gate can do about a visitor: ask again once nobody answered, or let them in. */
export const DeskButtons: FC<DeskButtonsProps> = ({ request, action: { isRunning, run } }) => {
  const ticks = useTicks(request.ringFrom !== null, SECOND_MS);
  const act = async (task: (id: string) => Promise<void>) => {
    await run(() => task(request.id));
    touch("visitors");
  };
  if (request.status === "approved") {
    return (
      <Button disabled={isRunning} onClick={() => act(admitRequest)}>
        Let In
      </Button>
    );
  }
  return (
    canRing(request, ticks) && (
      <Button variant="secondary" disabled={isRunning} onClick={() => act(ringAgain)}>
        <LineIcon name="bell" className="size-4" />
        Ring Again
      </Button>
    )
  );
};
