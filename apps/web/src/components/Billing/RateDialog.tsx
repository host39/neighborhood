import type { RateResponse } from "@neighborhood/contracts";
import { refusal } from "@web/api/client";
import { setRate } from "@web/api/routes/billing";
import { monthOptions } from "@web/components/Billing/months";
import { Field } from "@web/components/Form/Field";
import { Select } from "@web/components/Form/Select";
import { FormDialog } from "@web/components/Modal/FormDialog";
import { currentMonth, parseMoney } from "@web/format";
import { touch } from "@web/live/events";
import { type FC, useState } from "react";

/** Until the first rate says otherwise. */
export const CURRENCY = "INR";

export const RateDialog: FC<{ latest?: RateResponse; onClose: () => void }> = ({
  latest,
  onClose,
}) => {
  const [month, setMonth] = useState(currentMonth());
  const [price, setPrice] = useState("");
  const [currency, setCurrency] = useState(latest?.currency ?? CURRENCY);

  const submit = async () => {
    const amount = parseMoney(price, currency);
    if (!amount) {
      throw refusal(
        "Enter a price such as 3 or 3.50, and a currency such as INR.",
        "VALIDATION_ERROR"
      );
    }
    await setRate(month, { price: amount, currency });
    touch("bills");
  };

  return (
    <FormDialog title="Set Rate" action="Set Rate" onSubmit={submit} onClose={onClose}>
      <Select
        label="From This Month On"
        options={monthOptions()}
        value={month}
        onChange={(event) => setMonth(event.target.value)}
      />
      <div className="grid grid-cols-[1fr_6rem] gap-3">
        <Field
          label="Price for Each Square Foot"
          inputMode="decimal"
          required
          autoComplete="off"
          data-focus
          value={price}
          onChange={(event) => setPrice(event.target.value)}
        />
        <Field
          label="Currency"
          required
          maxLength={3}
          autoComplete="off"
          value={currency}
          onChange={(event) => setCurrency(event.target.value.toUpperCase())}
        />
      </div>
      <p className="text-muted">Bills that were issued already do not change.</p>
    </FormDialog>
  );
};
