import { publishSlots } from "@web/api/routes/amenities";
import { planSlots } from "@web/components/Amenities/slots";
import { Field } from "@web/components/Form/Field";
import { FormDialog } from "@web/components/Modal/FormDialog";
import { toLocalInput } from "@web/format";
import { touch } from "@web/live/events";
import { type FC, useState } from "react";

/** The server takes this many at once. */
const SLOTS_MAX = 100;
const DAY_MS = 86_400_000;

const dayFromNow = (days: number) =>
  toLocalInput(new Date(Date.now() + days * DAY_MS)).slice(0, 10);

export const SlotsDialog: FC<{ amenityId: string; onClose: () => void }> = ({
  amenityId,
  onClose,
}) => {
  const [plan, setPlan] = useState({
    firstDay: dayFromNow(1),
    lastDay: dayFromNow(7),
    from: "06:00",
    to: "10:00",
    minutes: "60",
    capacity: "1",
  });
  const change = (field: keyof typeof plan) => (event: { target: { value: string } }) =>
    setPlan((current) => ({ ...current, [field]: event.target.value }));
  const slots = planSlots({
    ...plan,
    minutes: Number(plan.minutes),
    capacity: Number(plan.capacity),
  });
  const isTooMuch = slots.length > SLOTS_MAX;
  return (
    <FormDialog
      title="Add Slots"
      action="Add Slots"
      isReady={slots.length > 0 && !isTooMuch}
      onSubmit={async () => {
        await publishSlots(amenityId, slots);
        touch("reservations");
      }}
      onClose={onClose}
    >
      <div className="grid grid-cols-2 gap-3">
        <Field
          label="First Day"
          type="date"
          required
          value={plan.firstDay}
          onChange={change("firstDay")}
        />
        <Field
          label="Last Day"
          type="date"
          required
          value={plan.lastDay}
          onChange={change("lastDay")}
        />
        <Field label="From" type="time" required value={plan.from} onChange={change("from")} />
        <Field label="To" type="time" required value={plan.to} onChange={change("to")} />
        <Field
          label="Minutes for Each Slot"
          type="number"
          min={5}
          max={1440}
          required
          value={plan.minutes}
          onChange={change("minutes")}
        />
        <Field
          label="Households in Each Slot"
          type="number"
          min={1}
          max={1000}
          required
          value={plan.capacity}
          onChange={change("capacity")}
        />
      </div>
      <p role="status" className={isTooMuch ? "text-danger" : "text-muted"}>
        {isTooMuch
          ? `This makes ${slots.length} slots. Add at most ${SLOTS_MAX} at once.`
          : `This makes ${slots.length} ${slots.length === 1 ? "slot" : "slots"}.`}
      </p>
    </FormDialog>
  );
};
