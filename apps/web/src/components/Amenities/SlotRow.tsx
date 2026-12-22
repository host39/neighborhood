import type { SlotResponse } from "@neighborhood/contracts";
import { cancelReservation, reserveSlot, withdrawSlot } from "@web/api/routes/amenities";
import Button from "@web/components/Button/Button";
import { Pill } from "@web/components/Lists/Pill";
import { Row } from "@web/components/Lists/Row";
import { FormDialog } from "@web/components/Modal/FormDialog";
import { formatTime } from "@web/format";
import { useAction } from "@web/hooks/useAction";
import { touch } from "@web/live/events";
import { useSession } from "@web/session/context";
import { type FC, useState } from "react";

type SlotRowProps = {
  slot: SlotResponse;
  /** For which of their homes the person books. Absent for people who live elsewhere. */
  householdId?: string;
};

const hasBegun = ({ startsAt }: SlotResponse) => new Date(startsAt) <= new Date();

const SlotState: FC<{ slot: SlotResponse }> = ({ slot }) => {
  if (slot.reservationId) {
    return <Pill tone="good">Booked by You</Pill>;
  }
  if (hasBegun(slot)) {
    return <Pill tone="plain">Started</Pill>;
  }
  return slot.reserved < slot.capacity ? (
    <Pill tone="good">Free</Pill>
  ) : (
    <Pill tone="plain">Booked</Pill>
  );
};

export const SlotRow: FC<SlotRowProps> = ({ slot, householdId }) => {
  const { isAdministrator } = useSession();
  const { isRunning, error, run } = useAction();
  const [isWithdrawing, setIsWithdrawing] = useState(false);
  const { reservationId } = slot;
  const free = slot.capacity - slot.reserved;
  const hasStarted = hasBegun(slot);
  const isOver = new Date(slot.endsAt) <= new Date();

  const change = async (task: () => Promise<unknown>) => {
    await run(task);
    // Also after a refusal, because somebody else may have taken the last place.
    touch("reservations");
  };

  return (
    <>
      <Row
        title={`${formatTime(slot.startsAt)} to ${formatTime(slot.endsAt)}`}
        detail={error ?? (slot.capacity > 1 && `${free} of ${slot.capacity} places free`)}
        end={
          <>
            <SlotState slot={slot} />
            {!hasStarted && reservationId && (
              <Button
                variant="secondary"
                disabled={isRunning}
                onClick={() => change(() => cancelReservation(reservationId))}
              >
                Cancel
              </Button>
            )}
            {!hasStarted && !reservationId && free > 0 && householdId && (
              <Button
                disabled={isRunning}
                onClick={() => change(() => reserveSlot(slot.id, householdId))}
              >
                Book
              </Button>
            )}
            {isAdministrator && !isOver && (
              <Button variant="secondary" onClick={() => setIsWithdrawing(true)}>
                Remove
              </Button>
            )}
          </>
        }
      />
      {isWithdrawing && (
        <FormDialog
          title="Remove This Slot?"
          action="Remove Slot"
          isDanger
          onSubmit={async () => {
            await withdrawSlot(slot.id);
            touch("reservations");
          }}
          onClose={() => setIsWithdrawing(false)}
        >
          <p>
            {slot.reserved > 0
              ? "The households that booked it are told that it is cancelled."
              : "Nobody has booked it."}
          </p>
        </FormDialog>
      )}
    </>
  );
};
