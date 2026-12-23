import type { PassResponse, VisitorKind, Weekday } from "@neighborhood/contracts";
import { refusal } from "@web/api/client";
import { createPass } from "@web/api/routes/gate";
import { Choices } from "@web/components/Form/Choices";
import { Field } from "@web/components/Form/Field";
import { HomeSelect } from "@web/components/Form/HomeSelect";
import { Switch } from "@web/components/Form/Switch";
import { FormDialog } from "@web/components/Modal/FormDialog";
import { KIND_LABELS, toLocalInput, WEEKDAYS } from "@web/format";
import { useSession } from "@web/session/context";
import { type FC, useState } from "react";

const HOUR_MS = 3_600_000;
/** How long a pass lasts unless the person says otherwise. */
const SINGLE_HOURS = 12;
const WEEKLY_HOURS = 24 * 90;

const KINDS = (Object.keys(KIND_LABELS) as VisitorKind[]).map((value) => ({
  value,
  label: KIND_LABELS[value],
}));

const later = (hours: number) => toLocalInput(new Date(Date.now() + hours * HOUR_MS));

type PassDialogProps = {
  onCreated: (pass: PassResponse) => void;
  onClose: () => void;
};

export const PassDialog: FC<PassDialogProps> = ({ onCreated, onClose }) => {
  const { homes } = useSession();
  const [householdId, setHouseholdId] = useState(homes[0]?.id ?? "");
  const [kind, setKind] = useState<VisitorKind>("guest");
  const [visitorName, setVisitorName] = useState("");
  const [people, setPeople] = useState("1");
  const [vehicle, setVehicle] = useState("");
  const [validFrom, setValidFrom] = useState(later(0));
  const [validUntil, setValidUntil] = useState(later(SINGLE_HOURS));
  const [isWeekly, setIsWeekly] = useState(false);
  const [days, setDays] = useState<Weekday[]>(WEEKDAYS.map(({ value }) => value));
  const [from, setFrom] = useState("07:00");
  const [to, setTo] = useState("09:00");

  const changeWeekly = (next: boolean) => {
    setIsWeekly(next);
    setValidUntil(later(next ? WEEKLY_HOURS : SINGLE_HOURS));
  };

  const submit = async () => {
    if (isWeekly && days.length === 0) {
      throw refusal("Choose at least one day.", "VALIDATION_ERROR");
    }
    onCreated(
      await createPass({
        householdId,
        kind,
        visitorName: visitorName.trim(),
        people: Number(people),
        vehicle: (kind === "cab" && vehicle.trim()) || undefined,
        validFrom: new Date(validFrom).toISOString(),
        validUntil: new Date(validUntil).toISOString(),
        weekly: isWeekly ? { days, from, to } : undefined,
      })
    );
  };

  return (
    <FormDialog title="New Gate Pass" action="Create Pass" onSubmit={submit} onClose={onClose}>
      <Choices
        label="Kind of Visitor"
        value={kind}
        options={KINDS}
        onChange={(next) => {
          setKind(next);
          changeWeekly(next === "help");
        }}
      />
      <Field
        label="Name"
        required
        maxLength={80}
        data-focus
        value={visitorName}
        onChange={(event) => setVisitorName(event.target.value)}
      />
      <div className="grid grid-cols-2 gap-3">
        <Field
          label="People"
          type="number"
          required
          min={1}
          max={20}
          value={people}
          onChange={(event) => setPeople(event.target.value)}
        />
        {kind === "cab" && (
          <Field
            label="Number Plate"
            maxLength={20}
            autoComplete="off"
            value={vehicle}
            onChange={(event) => setVehicle(event.target.value)}
          />
        )}
      </div>
      <HomeSelect value={householdId} onChange={setHouseholdId} />
      <Switch
        label="Comes Regularly"
        detail={isWeekly ? undefined : "Off, the pass lets one visit in."}
        isOn={isWeekly}
        onChange={changeWeekly}
      />
      {isWeekly && (
        <>
          <fieldset className="flex flex-wrap gap-2">
            <legend className="field-label mb-1.5">Days</legend>
            {WEEKDAYS.map(({ value, label }) => (
              <button
                key={value}
                type="button"
                aria-pressed={days.includes(value)}
                className={`chip ${days.includes(value) ? "chip-active" : ""}`}
                onClick={() =>
                  setDays((current) =>
                    current.includes(value)
                      ? current.filter((day) => day !== value)
                      : [...current, value]
                  )
                }
              >
                {label}
              </button>
            ))}
          </fieldset>
          <div className="grid grid-cols-2 gap-3">
            <Field
              label="From"
              type="time"
              required
              value={from}
              onChange={(event) => setFrom(event.target.value)}
            />
            <Field
              label="To"
              type="time"
              required
              value={to}
              onChange={(event) => setTo(event.target.value)}
            />
          </div>
        </>
      )}
      <div className="grid gap-3 sm:grid-cols-2">
        <Field
          label="Valid From"
          type="datetime-local"
          required
          value={validFrom}
          onChange={(event) => setValidFrom(event.target.value)}
        />
        <Field
          label="Valid Until"
          type="datetime-local"
          required
          value={validUntil}
          onChange={(event) => setValidUntil(event.target.value)}
        />
      </div>
    </FormDialog>
  );
};
