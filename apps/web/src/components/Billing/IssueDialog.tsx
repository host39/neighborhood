import type { RateResponse } from "@neighborhood/contracts";
import { describeError } from "@web/api/client";
import { issueBills, previewBills } from "@web/api/routes/billing";
import { monthOptions } from "@web/components/Billing/months";
import Button from "@web/components/Button/Button";
import { Field } from "@web/components/Form/Field";
import { Select } from "@web/components/Form/Select";
import { FormDialog } from "@web/components/Modal/FormDialog";
import { Modal } from "@web/components/Modal/Modal";
import { Notice } from "@web/components/Notice/Notice";
import { currentMonth, formatDate, formatMoney, formatMonth, toLocalInput } from "@web/format";
import { useRemote } from "@web/hooks/useRemote";
import { touch } from "@web/live/events";
import { type FC, useState } from "react";

type IssueDialogProps = {
  /** The latest first. */
  rates: RateResponse[];
  onClose: () => void;
};

const homes = (count: number) => (count === 1 ? "1 Home" : `${count.toLocaleString()} Homes`);

export const IssueDialog: FC<IssueDialogProps> = ({ rates, onClose }) => {
  const [month, setMonth] = useState(currentMonth());
  const [dueOn, setDueOn] = useState("");
  const [outcome, setOutcome] = useState<string>();
  const rate = rates.find((candidate) => candidate.month <= month);
  const { data: preview, error } = useRemote(
    rate && !outcome ? `${month} ${dueOn}` : undefined,
    (signal) => previewBills(month, dueOn, signal)
  );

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
    // The day that was shown, also when midnight passed meanwhile.
    const { issued, amount } = await issueBills({ month, dueOn: preview?.dueOn });
    touch("bills");
    return issued
      ? `${homes(issued)} billed for ${formatMonth(month)}, ${rate && formatMoney(amount, rate.currency)} in all.`
      : `Every home already has its bill for ${formatMonth(month)}.`;
  };
  return (
    <FormDialog
      title="Issue Bills"
      action="Issue Bills"
      isReady={(preview?.homes ?? 0) > 0}
      onSubmit={async () => setOutcome(await submit())}
      onDone={() => undefined}
      onClose={onClose}
    >
      <div className="grid grid-cols-2 gap-3">
        <Select
          label="Month"
          options={monthOptions()}
          value={month}
          onChange={(event) => setMonth(event.target.value)}
        />
        <Field
          label="Due Date"
          type="date"
          min={toLocalInput(new Date()).slice(0, 10)}
          value={dueOn || (preview?.dueOn ?? "")}
          onChange={(event) => setDueOn(event.target.value)}
        />
      </div>
      {!rate && <p className="text-muted">Set a rate for this month or an earlier one first.</p>}
      {error !== undefined && <Notice tone="error">{describeError(error)}</Notice>}
      {rate && preview && (
        <div className="card">
          <p className="flex justify-between gap-3 font-semibold">
            <span>{homes(preview.homes)}</span>
            <span>{formatMoney(preview.amount, preview.currency)}</span>
          </p>
          <p className="text-xs text-muted">
            {preview.homes === 0
              ? `Every home already has its bill for ${formatMonth(month)}.`
              : `From ${formatMoney(preview.smallest, preview.currency)} to ${formatMoney(preview.largest, preview.currency)} each, at ${formatMoney(rate.price, rate.currency)} for each square foot. Due ${formatDate(preview.dueOn)}.`}
          </p>
        </div>
      )}
      <p className="text-xs text-muted">
        Residents are told at once. Homes that have a bill for this month are left out.
      </p>
    </FormDialog>
  );
};
