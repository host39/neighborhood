import type { ReservationResponse } from "@neighborhood/contracts";
import { cancelReservation } from "@web/api/routes/amenities";
import Button from "@web/components/Button/Button";
import { Row } from "@web/components/Lists/Row";
import { formatSpan } from "@web/format";
import { useAction } from "@web/hooks/useAction";
import { touch } from "@web/live/events";
import type { FC } from "react";

export const ReservationRow: FC<{ reservation: ReservationResponse }> = ({ reservation }) => {
  const { isRunning, error, run } = useAction();
  return (
    <Row
      title={reservation.amenityName}
      detail={
        error ??
        `${reservation.householdLabel}, ${formatSpan(reservation.startsAt, reservation.endsAt)}`
      }
      end={
        new Date(reservation.startsAt) > new Date() && (
          <Button
            variant="secondary"
            disabled={isRunning}
            onClick={async () => {
              await run(() => cancelReservation(reservation.id));
              touch("reservations");
            }}
          >
            Cancel
            <span className="sr-only"> {reservation.amenityName}</span>
          </Button>
        )
      }
    />
  );
};
