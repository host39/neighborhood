import type { RateResponse } from "@neighborhood/contracts";
import { issueBills } from "@web/api/routes/billing";
import { monthOptions } from "@web/components/Billing/months";
import Button from "@web/components/Button/Button";
import { Select } from "@web/components/Form/Select";
import { FormDialog } from "@web/components/Modal/FormDialog";
import { Modal } from "@web/components/Modal/Modal";
import { currentMonth, formatMoney, formatMonth } from "@web/format";
import { touch } from "@web/live/events";
import { type FC, useState } from "react";

type IssueDialogProps = {
  /** The latest first. */
  rates: RateResponse[];
  onClose: () => void;
};

export const IssueDialog: FC<IssueDialogProps> = ({ rates, onClose }) => {
  const [month, setMonth] = useState(currentMonth());
  const [outcome, setOutcome] = useState<string>();
  const rate = rates.find((candidate) => candidate.month <= month);

  if (outcome) {
    return (
      <Modal
        title="Bills Issued"
        onClose={onClose}
        footer={<Button onClick={onClose}>Done</Button>}
      >
        <p>{outcome}</p>
      </Modal>
    );
  }
  const submit = async () => {
    const { issued, amount } = await issueBills(month);
    touch("bills");
    const homes = issued === 1 ? "1 household" : `${issued} households`;
    const total = rate && formatMoney(amount, rate.currency);
    return issued
      ? `${homes} billed for ${formatMonth(month)}, ${total} in all.`
      : `Every household already has its bill for ${formatMonth(month)}.`;
  };
  return (
    <FormDialog
      title="Issue Bills"
      action="Issue Bills"
      isReady={rate !== undefined}
      onSubmit={async () => setOutcome(await submit())}
      onDone={() => undefined}
      onClose={onClose}
    >
      <Select
        label="Month"
        options={monthOptions()}
        value={month}
        onChange={(event) => setMonth(event.target.value)}
      />
      <p className="text-muted">
        {rate
          ? `${formatMoney(rate.price, rate.currency)} for each square foot. Households that have a bill for this month are left out.`
          : "Set a rate for this month or an earlier one first."}
      </p>
    </FormDialog>
  );
};
