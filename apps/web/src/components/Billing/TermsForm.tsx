import type { BillingTerms } from "@neighborhood/contracts";
import { refusal } from "@web/api/client";
import { setTerms } from "@web/api/routes/billing";
import Button from "@web/components/Button/Button";
import { Field } from "@web/components/Form/Field";
import { Select } from "@web/components/Form/Select";
import { Notice } from "@web/components/Notice/Notice";
import { moneyInput, parseMoney } from "@web/format";
import { useAction } from "@web/hooks/useAction";
import { touch } from "@web/live/events";
import { type FC, useState } from "react";

const LAST_DAY = 28;
const REMINDERS = [0, 1, 2, 3, 5, 7, 14];

const DAYS = Array.from({ length: LAST_DAY }, (_, index) => ({
  value: String(index + 1),
  label: `Day ${index + 1} of the Month`,
}));

const reminderLabel = (days: number) =>
  days === 0 ? "No Reminder" : `${days} ${days === 1 ? "Day" : "Days"} Before`;

type TermsFormProps = { terms: BillingTerms; currency: string };

export const TermsForm: FC<TermsFormProps> = ({ terms, currency }) => {
  const [dueDay, setDueDay] = useState(String(terms.dueDay));
  const [reminderDays, setReminderDays] = useState(String(terms.reminderDays));
  const [lateFee, setLateFee] = useState(moneyInput(terms.lateFee, currency));
  const { isRunning, error, run } = useAction();
  const isSaved =
    dueDay === String(terms.dueDay) &&
    reminderDays === String(terms.reminderDays) &&
    lateFee === moneyInput(terms.lateFee, currency);

  const save = async () => {
    const isFree = /^0*([.,]0*)?$/.test(lateFee.trim());
    const fee = isFree ? 0 : parseMoney(lateFee, currency);
    if (fee === undefined) {
      throw refusal("Enter a late fee such as 200, or 0 for none.", "VALIDATION_ERROR");
    }
    await setTerms({ dueDay: Number(dueDay), reminderDays: Number(reminderDays), lateFee: fee });
    touch("bills");
  };

  return (
    <form
      className="flex flex-col gap-4"
      onSubmit={(event) => {
        event.preventDefault();
        run(save);
      }}
    >
      <div className="grid gap-3 sm:grid-cols-3">
        <Select
          label="Due By"
          options={DAYS}
          value={dueDay}
          onChange={(event) => setDueDay(event.target.value)}
        />
        <Field
          label={`Late Fee (${currency})`}
          inputMode="decimal"
          autoComplete="off"
          value={lateFee}
          onChange={(event) => setLateFee(event.target.value)}
        />
        <Select
          label="Remind Residents"
          options={REMINDERS.map((days) => ({ value: String(days), label: reminderLabel(days) }))}
          value={reminderDays}
          onChange={(event) => setReminderDays(event.target.value)}
        />
      </div>
      <p className="text-xs text-muted">
        Bills that were issued already keep their due date and late fee.
      </p>
      {error && <Notice tone="error">{error}</Notice>}
      <Button type="submit" className="self-start" disabled={isRunning || isSaved}>
        Save
      </Button>
    </form>
  );
};
