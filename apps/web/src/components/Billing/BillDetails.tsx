import type { BillResponse } from "@neighborhood/contracts";
import { fetchBill, fetchBills } from "@web/api/routes/billing";
import { BillActions } from "@web/components/Billing/BillActions";
import { BillRow } from "@web/components/Billing/BillRow";
import { billState, METHODS } from "@web/components/Billing/status";
import { PageTitle } from "@web/components/Layout/PageTitle";
import { ListView } from "@web/components/Lists/ListView";
import { Pill } from "@web/components/Lists/Pill";
import { RemoteView } from "@web/components/Lists/RemoteView";
import { Row } from "@web/components/Lists/Row";
import { Notice } from "@web/components/Notice/Notice";
import {
  formatArea,
  formatDate,
  formatDay,
  formatMoment,
  formatMoney,
  formatMonth,
} from "@web/format";
import { useList } from "@web/hooks/useList";
import { useRemote } from "@web/hooks/useRemote";
import { useLive } from "@web/live/events";
import { useSession } from "@web/session/context";
import type { FC } from "react";

const HISTORY = 12;

const Money: FC<{ amount: number; currency: string }> = ({ amount, currency }) => (
  <span className="font-medium">{formatMoney(amount, currency)}</span>
);

/** What the amount is made of, and what happened to the bill. */
const Lines: FC<{ bill: BillResponse }> = ({ bill }) => {
  const { currency, payment, lateFee, dueOn } = bill;
  const maintenance = bill.charges.reduce((left, charge) => left - charge.amount, bill.amount);
  return (
    <ul className="divide-y divide-line">
      <Row
        title="Maintenance"
        detail={`${formatMoney(bill.price, currency)} × ${formatArea(bill.area)}`}
        end={<Money amount={maintenance} currency={currency} />}
      />
      {bill.charges.map(({ name, amount }) => (
        <Row key={name} title={name} end={<Money amount={amount} currency={currency} />} />
      ))}
      {(payment?.lateFee ?? 0) > 0 && (
        <Row title="Late Fee" end={<Money amount={payment?.lateFee ?? 0} currency={currency} />} />
      )}
      {bill.status === "overdue" && lateFee > 0 && (
        <Row title="Late Fee" end={<Money amount={lateFee} currency={currency} />} />
      )}
      <Row
        title="Due Date"
        detail={
          bill.status === "due" && lateFee > 0
            ? `Late fee of ${formatMoney(lateFee, currency)} after this`
            : undefined
        }
        end={<span className="font-medium">{formatDate(dueOn)}</span>}
      />
      {payment && (
        <Row
          title="Paid"
          detail={`${METHODS[payment.method]}, noted down ${formatMoment(payment.recordedAt)}`}
          end={<span className="font-medium">{formatDate(payment.paidOn)}</span>}
        />
      )}
      <Row
        title="Issued"
        detail={bill.remindedAt ? `Reminder sent ${formatMoment(bill.remindedAt)}` : undefined}
        end={<span className="font-medium">{formatDay(bill.issuedAt)}</span>}
      />
    </ul>
  );
};

const Earlier: FC<{ bill: BillResponse }> = ({ bill }) => {
  const list = useList(
    `bills of ${bill.householdId}`,
    (_, signal) => fetchBills({ householdId: bill.householdId }, HISTORY, signal),
    useLive("bills")
  );
  const others = list.data?.items.filter(({ id }) => id !== bill.id) ?? [];
  return (
    <section>
      <h3 className="section-heading border-b border-line pb-2">Other Bills of This Home</h3>
      <ListView
        list={{
          ...list,
          data: list.data && { items: others, total: others.length },
          showMore: undefined,
        }}
        empty="No Other Bills"
      >
        {(other) => <BillRow key={other.id} bill={other} />}
      </ListView>
    </section>
  );
};

export const BillDetails: FC<{ id: string }> = ({ id }) => {
  const { isAdministrator } = useSession();
  const remote = useRemote(id, () => fetchBill(id), useLive("bills"));
  return (
    <RemoteView remote={remote}>
      {(bill) => {
        const { label, tone } = billState(bill);
        const paid = bill.payment && bill.amount + bill.payment.lateFee;
        return (
          <div className="flex flex-col gap-4">
            <PageTitle page={`Bill for ${formatMonth(bill.month)}`} />
            <div className="card">
              <p className="flex items-center justify-between gap-2 text-[13px] text-muted">
                {bill.householdLabel}, {formatMonth(bill.month)}
                <Pill tone={tone}>{label}</Pill>
              </p>
              <h2
                className={`text-3xl font-semibold ${bill.status === "overdue" ? "text-danger" : ""}`}
              >
                {formatMoney(paid ?? (bill.owed || bill.amount), bill.currency)}
              </h2>
            </div>
            {bill.voidedAt && (
              <Notice tone="warning">
                This bill was withdrawn on {formatDay(bill.voidedAt)}. {bill.voidReason}
              </Notice>
            )}
            {isAdministrator ? (
              <BillActions key={`${bill.id} ${bill.status}`} bill={bill} />
            ) : (
              bill.owed > 0 && (
                <p className="text-[13px] text-muted">
                  Pay the office as you do today. They mark the bill as paid here.
                </p>
              )
            )}
            <Lines bill={bill} />
            <Earlier bill={bill} />
          </div>
        );
      }}
    </RemoteView>
  );
};
