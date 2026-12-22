import type { BillResponse } from "@neighborhood/contracts";
import { Pill } from "@web/components/Lists/Pill";
import { Row } from "@web/components/Lists/Row";
import { formatArea, formatMoney, formatMonth } from "@web/format";
import path from "@web/routes/path";
import type { FC } from "react";
import { generatePath } from "react-router-dom";

export const BillRow: FC<{ bill: BillResponse; isSelected?: boolean }> = ({ bill, isSelected }) => (
  <Row
    to={generatePath(path.bill, { id: bill.id })}
    isSelected={isSelected}
    title={`${bill.householdLabel}, ${formatMonth(bill.month)}`}
    detail={`${formatArea(bill.area)} at ${formatMoney(bill.price, bill.currency)}`}
    end={
      <>
        {bill.voidedAt && <Pill tone="bad">Withdrawn</Pill>}
        <span className={`font-semibold ${bill.voidedAt ? "text-muted line-through" : ""}`}>
          {formatMoney(bill.amount, bill.currency)}
        </span>
      </>
    }
  />
);
