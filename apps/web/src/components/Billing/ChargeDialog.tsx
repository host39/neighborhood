import type { ChargeBasis, ExtraChargeResponse } from "@neighborhood/contracts";
import { refusal } from "@web/api/client";
import { saveCharge } from "@web/api/routes/billing";
import { BASES } from "@web/components/Billing/charges";
import { Field } from "@web/components/Form/Field";
import { Select } from "@web/components/Form/Select";
import { FormDialog } from "@web/components/Modal/FormDialog";
import { moneyInput, parseMoney } from "@web/format";
import { touch } from "@web/live/events";
import { type FC, useState } from "react";

type ChargeDialogProps = {
  /** Absent for a new one. */
  charge?: ExtraChargeResponse;
  currency: string;
  onClose: () => void;
};

export const ChargeDialog: FC<ChargeDialogProps> = ({ charge, currency, onClose }) => {
  const [name, setName] = useState(charge?.name ?? "");
  const [basis, setBasis] = useState<ChargeBasis>(charge?.basis ?? "home");
  const [price, setPrice] = useState(charge ? moneyInput(charge.price, currency) : "");
  const submit = async () => {
    const amount = parseMoney(price, currency);
    if (!amount) {
      throw refusal("Enter an amount such as 400 or 0.50.", "VALIDATION_ERROR");
    }
    await saveCharge(charge?.id, { name: name.trim(), basis, price: amount });
    touch("bills");
  };
  return (
    <FormDialog
      title={charge ? "Edit Charge" : "Add Charge"}
      action="Save"
      onSubmit={submit}
      onClose={onClose}
    >
      <Field
        label="Name"
        required
        maxLength={60}
        placeholder="Water"
        data-focus
        value={name}
        onChange={(event) => setName(event.target.value)}
      />
      <div className="grid grid-cols-2 gap-3">
        <Select
          label="Who Pays"
          options={(Object.keys(BASES) as ChargeBasis[]).map((value) => ({
            value,
            label: BASES[value],
          }))}
          value={basis}
          onChange={(event) => setBasis(event.target.value as ChargeBasis)}
        />
        <Field
          label={`Amount (${currency})`}
          inputMode="decimal"
          required
          autoComplete="off"
          value={price}
          onChange={(event) => setPrice(event.target.value)}
        />
      </div>
      <p className="text-xs text-muted">Bills that were issued already do not change.</p>
    </FormDialog>
  );
};
