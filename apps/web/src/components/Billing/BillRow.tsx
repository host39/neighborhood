import type { BillResponse } from "@neighborhood/contracts";
import { billState } from "@web/components/Billing/status";
import { Pill } from "@web/components/Lists/Pill";
import { Row } from "@web/components/Lists/Row";
import { formatDate, formatMoney, formatMonth } from "@web/format";
import path from "@web/routes/path";
import type { FC } from "react";
import { generatePath } from "react-router-dom";

export const BillRow: FC<{ bill: BillResponse; isSelected?: boolean }> = ({ bill, isSelected }) => {
  const { label, tone } = billState(bill);
  const day = bill.payment
    ? `Paid ${formatDate(bill.payment.paidOn)}`
    : `Due ${formatDate(bill.dueOn)}`;
  const amount = bill.payment ? bill.amount + bill.payment.lateFee : bill.owed || bill.amount;
  return (
    <Row
      to={generatePath(path.bill, { id: bill.id })}
      isSelected={isSelected}
      title={`${bill.householdLabel}, ${formatMonth(bill.month)}`}
      detail={bill.status === "void" ? undefined : day}
      end={
        <>
          <Pill tone={tone}>{label}</Pill>
          <span
            className={`font-semibold ${bill.status === "void" ? "text-muted line-through" : ""}`}
          >
            {formatMoney(amount, bill.currency)}
          </span>
        </>
      }
    />
  );
};
