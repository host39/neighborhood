import { fetchBill, voidBill } from "@web/api/routes/billing";
import Button from "@web/components/Button/Button";
import { Field } from "@web/components/Form/Field";
import { PageTitle } from "@web/components/Layout/PageTitle";
import { Facts } from "@web/components/Lists/Facts";
import { RemoteView } from "@web/components/Lists/RemoteView";
import { FormDialog } from "@web/components/Modal/FormDialog";
import { Notice } from "@web/components/Notice/Notice";
import { formatArea, formatDay, formatMoney, formatMonth } from "@web/format";
import { useRemote } from "@web/hooks/useRemote";
import { touch, useLive } from "@web/live/events";
import { useSession } from "@web/session/context";
import { type FC, useState } from "react";

export const BillDetails: FC<{ id: string }> = ({ id }) => {
  const { isAdministrator } = useSession();
  const [isVoiding, setIsVoiding] = useState(false);
  const [reason, setReason] = useState("");
  const remote = useRemote(id, () => fetchBill(id), useLive("bills"));
  return (
    <RemoteView remote={remote}>
      {(bill) => (
        <div className="flex flex-col gap-4">
          <PageTitle page={`Bill for ${formatMonth(bill.month)}`} />
          <div>
            <p className="text-muted">
              {bill.householdLabel}, {formatMonth(bill.month)}
            </p>
            <h2 className="text-3xl font-semibold">{formatMoney(bill.amount, bill.currency)}</h2>
          </div>
          {bill.voidedAt && (
            <Notice tone="warning">
              This bill was withdrawn on {formatDay(bill.voidedAt)}. {bill.voidReason}
            </Notice>
          )}
          <Facts
            facts={{
              "Floor Area": formatArea(bill.area),
              "Price for Each Square Foot": formatMoney(bill.price, bill.currency),
              Issued: formatDay(bill.issuedAt),
            }}
          />
          {isAdministrator && !bill.voidedAt && (
            <Button variant="secondary" className="self-start" onClick={() => setIsVoiding(true)}>
              Withdraw Bill
            </Button>
          )}
          {isVoiding && (
            <FormDialog
              title="Withdraw This Bill?"
              action="Withdraw Bill"
              isDanger
              onSubmit={async () => {
                await voidBill(id, reason.trim());
                touch("bills");
              }}
              onClose={() => setIsVoiding(false)}
            >
              <p>
                The household still sees it with your reason. Issuing bills for this month again
                makes a new one.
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
        </div>
      )}
    </RemoteView>
  );
};
