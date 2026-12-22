import type { RateResponse } from "@neighborhood/contracts";
import { fetchBills, fetchRates } from "@web/api/routes/billing";
import { BillDetails } from "@web/components/Billing/BillDetails";
import { BillRow } from "@web/components/Billing/BillRow";
import { IssueDialog } from "@web/components/Billing/IssueDialog";
import { monthOptions } from "@web/components/Billing/months";
import { RateDialog } from "@web/components/Billing/RateDialog";
import Button from "@web/components/Button/Button";
import { Select } from "@web/components/Form/Select";
import { PageHeader } from "@web/components/Layout/PageHeader";
import { PageTitle } from "@web/components/Layout/PageTitle";
import { SplitPage } from "@web/components/Layout/SplitPage";
import { ListView } from "@web/components/Lists/ListView";
import { currentMonth, formatMoney } from "@web/format";
import { useList } from "@web/hooks/useList";
import { useRemote } from "@web/hooks/useRemote";
import { useLive } from "@web/live/events";
import path from "@web/routes/path";
import { useSession } from "@web/session/context";
import { type FC, useState } from "react";
import { useParams } from "react-router-dom";

const MONTHS = [{ value: "", label: "Every Month" }, ...monthOptions()];

function describeRate(rates?: RateResponse[]): string | undefined {
  const rate = rates?.find(({ month }) => month <= currentMonth());
  return rate && `${formatMoney(rate.price, rate.currency)} for each square foot this month`;
}

const BillsPage: FC = () => {
  const { id } = useParams();
  const { isAdministrator } = useSession();
  const [month, setMonth] = useState("");
  const [dialog, setDialog] = useState<"rate" | "issue">();
  const live = useLive("bills");
  const { data: rates } = useRemote("rates", fetchRates, live);
  const bills = useList(
    `bills ${month}`,
    (wanted, signal) => fetchBills({ month: month || undefined }, wanted, signal),
    live
  );
  const title = isAdministrator ? "Billing" : "My Bills";
  return (
    <SplitPage back={path.bills} panel={id && <BillDetails id={id} />}>
      {!id && <PageTitle page={title} />}
      <PageHeader
        title={title}
        detail={describeRate(rates)}
        actions={
          isAdministrator && (
            <>
              <Button variant="secondary" onClick={() => setDialog("rate")}>
                Set Rate
              </Button>
              <Button disabled={!rates} onClick={() => setDialog("issue")}>
                Issue Bills
              </Button>
            </>
          )
        }
      />
      <div className="mb-2 max-w-48">
        <Select
          label="Month"
          options={MONTHS}
          value={month}
          onChange={(event) => setMonth(event.target.value)}
        />
      </div>
      <ListView list={bills} empty="No Bills Yet">
        {(bill) => <BillRow key={bill.id} bill={bill} isSelected={bill.id === id} />}
      </ListView>
      {dialog === "rate" && <RateDialog latest={rates?.[0]} onClose={() => setDialog(undefined)} />}
      {dialog === "issue" && rates && (
        <IssueDialog rates={rates} onClose={() => setDialog(undefined)} />
      )}
    </SplitPage>
  );
};

export default BillsPage;
