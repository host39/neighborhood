import type { BillResponse, PaymentMethod } from "@neighborhood/contracts";
import { payBill } from "@web/api/routes/billing";
import { METHODS } from "@web/components/Billing/status";
import { Field } from "@web/components/Form/Field";
import { Select } from "@web/components/Form/Select";
import { Switch } from "@web/components/Form/Switch";
import { FormDialog } from "@web/components/Modal/FormDialog";
import { formatMoney, toLocalInput } from "@web/format";
import { touch } from "@web/live/events";
import { type FC, useState } from "react";

const OPTIONS = (Object.keys(METHODS) as PaymentMethod[]).map((value) => ({
  value,
  label: METHODS[value],
}));

export const PaymentDialog: FC<{ bill: BillResponse; onClose: () => void }> = ({
  bill,
  onClose,
}) => {
  const today = toLocalInput(new Date()).slice(0, 10);
  const [method, setMethod] = useState<PaymentMethod>("upi");
  const [paidOn, setPaidOn] = useState(today);
  const [isWaived, setIsWaived] = useState(false);
  // The day of the payment decides about the late fee, as on the server.
  const lateFee = paidOn > bill.dueOn ? bill.lateFee : 0;
  const total = bill.amount + (isWaived ? 0 : lateFee);
  return (
    <FormDialog
      title="Mark as Paid"
      action="Mark as Paid"
      onSubmit={async () => {
        await payBill(bill.id, { method, paidOn, waiveLateFee: isWaived });
        touch("bills");
      }}
      onClose={onClose}
    >
      <p>
        {bill.householdLabel} paid{" "}
        <span className="font-semibold">{formatMoney(total, bill.currency)}</span>.
      </p>
      <div className="grid grid-cols-2 gap-3">
        <Select
          label="Paid By"
          options={OPTIONS}
          value={method}
          onChange={(event) => setMethod(event.target.value as PaymentMethod)}
        />
        <Field
          label="Paid On"
          type="date"
          required
          max={today}
          value={paidOn}
          onChange={(event) => setPaidOn(event.target.value)}
        />
      </div>
      {lateFee > 0 && (
        <Switch
          label="Waive the Late Fee"
          detail={`${formatMoney(lateFee, bill.currency)}, because the bill was paid late.`}
          isOn={isWaived}
          onChange={setIsWaived}
        />
      )}
    </FormDialog>
  );
};
