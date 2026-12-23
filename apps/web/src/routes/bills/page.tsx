import type { BillStanding, RateResponse } from "@neighborhood/contracts";
import { fetchBills, fetchRates } from "@web/api/routes/billing";
import { BillDetails } from "@web/components/Billing/BillDetails";
import { BillRow } from "@web/components/Billing/BillRow";
import { IssueDialog } from "@web/components/Billing/IssueDialog";
import { monthOptions } from "@web/components/Billing/months";
import Button from "@web/components/Button/Button";
import { ButtonLink } from "@web/components/Button/ButtonLink";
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

const STANDINGS: { value: BillStanding | ""; label: string }[] = [
  { value: "", label: "All" },
  { value: "unpaid", label: "Not Paid" },
  { value: "overdue", label: "Overdue" },
  { value: "paid", label: "Paid" },
];

function describeRate(rates?: RateResponse[]): string | undefined {
  const rate = rates?.find(({ month }) => month <= currentMonth());
  return rate && `${formatMoney(rate.price, rate.currency)} for each square foot this month`;
}

const BillsPage: FC = () => {
  const { id } = useParams();
  const { isAdministrator, isOnCommittee } = useSession();
  const [month, setMonth] = useState("");
  const [standing, setStanding] = useState<BillStanding | "">("");
  const [isIssuing, setIsIssuing] = useState(false);
  const live = useLive("bills");
  const { data: rates } = useRemote("rates", fetchRates, live);
  const bills = useList(
    `bills ${month} ${standing}`,
    (wanted, signal) =>
      fetchBills({ month: month || undefined, standing: standing || undefined }, wanted, signal),
    live
  );
  const title = isOnCommittee ? "Billing" : "My Bills";
  return (
    <SplitPage back={path.bills} panel={id && <BillDetails id={id} />}>
      {!id && <PageTitle page={title} />}
      <PageHeader
        title={title}
        detail={describeRate(rates)}
        actions={
          isAdministrator && (
            <>
              <ButtonLink to={path.billingSettings}>Billing Settings</ButtonLink>
              <Button disabled={!rates} onClick={() => setIsIssuing(true)}>
                Issue Bills
              </Button>
            </>
          )
        }
      />
      <div className="mb-2 grid max-w-md grid-cols-2 gap-3">
        <Select
          label="Status"
          options={STANDINGS}
          value={standing}
          onChange={(event) => setStanding(event.target.value as BillStanding | "")}
        />
        <Select
          label="Month"
          options={MONTHS}
          value={month}
          onChange={(event) => setMonth(event.target.value)}
        />
      </div>
      <ListView list={bills} empty={month || standing ? "No Bills Like This" : "No Bills Yet"}>
        {(bill) => <BillRow key={bill.id} bill={bill} isSelected={bill.id === id} />}
      </ListView>
      {isIssuing && rates && <IssueDialog rates={rates} onClose={() => setIsIssuing(false)} />}
    </SplitPage>
  );
};

export default BillsPage;
