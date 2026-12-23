import type { BillResponse } from "@neighborhood/contracts";
import { remindBill, unpayBill, voidBill } from "@web/api/routes/billing";
import { PaymentDialog } from "@web/components/Billing/PaymentDialog";
import Button from "@web/components/Button/Button";
import { Field } from "@web/components/Form/Field";
import { FormDialog } from "@web/components/Modal/FormDialog";
import { Notice } from "@web/components/Notice/Notice";
import { useAction } from "@web/hooks/useAction";
import { touch } from "@web/live/events";
import { type FC, useState } from "react";

type Dialog = "pay" | "unpay" | "void";

/** What administrators do with a bill. */
export const BillActions: FC<{ bill: BillResponse }> = ({ bill }) => {
  const [dialog, setDialog] = useState<Dialog>();
  const [reason, setReason] = useState("");
  const [isReminded, setIsReminded] = useState(false);
  const { isRunning, error, run } = useAction();
  const close = () => setDialog(undefined);

  if (bill.status === "void") {
    return null;
  }
  if (bill.status === "paid") {
    return (
      <>
        <Button variant="secondary" className="self-start" onClick={() => setDialog("unpay")}>
          Undo Payment
        </Button>
        {dialog === "unpay" && (
          <FormDialog
            title="Undo This Payment?"
            action="Undo Payment"
            isDanger
            onSubmit={async () => {
              await unpayBill(bill.id);
              touch("bills");
            }}
            onClose={close}
          >
            <p>The bill counts as not paid again. Do this when it was marked by mistake.</p>
          </FormDialog>
        )}
      </>
    );
  }
  return (
    <>
      <div className="flex flex-wrap gap-2">
        <Button data-shortcut="r" onClick={() => setDialog("pay")}>
          Mark as Paid
        </Button>
        <Button
          variant="secondary"
          data-shortcut="m"
          disabled={isRunning || isReminded}
          onClick={async () => {
            setIsReminded(await run(() => remindBill(bill.id)));
            touch("bills");
          }}
        >
          {isReminded ? "Reminder Sent" : "Send Reminder"}
        </Button>
        <Button variant="secondary" onClick={() => setDialog("void")}>
          Withdraw Bill
        </Button>
      </div>
      {error && <Notice tone="error">{error}</Notice>}
      {dialog === "pay" && <PaymentDialog bill={bill} onClose={close} />}
      {dialog === "void" && (
        <FormDialog
          title="Withdraw This Bill?"
          action="Withdraw Bill"
          isDanger
          onSubmit={async () => {
            await voidBill(bill.id, reason.trim());
            touch("bills");
          }}
          onClose={close}
        >
          <p>
            The household still sees it with your reason. Issuing bills for this month again makes a
            new one.
          </p>
          <Field
            label="Reason"
            required
            maxLength={500}
            data-focus
            value={reason}
            onChange={(event) => setReason(event.target.value)}
          />
        </FormDialog>
      )}
    </>
  );
};
