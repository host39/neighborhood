import type { ExtraChargeResponse } from "@neighborhood/contracts";
import { deleteCharge, fetchCharges, fetchRates, fetchTerms } from "@web/api/routes/billing";
import { ChargeDialog } from "@web/components/Billing/ChargeDialog";
import { BASES } from "@web/components/Billing/charges";
import { CURRENCY, RateDialog } from "@web/components/Billing/RateDialog";
import { TermsForm } from "@web/components/Billing/TermsForm";
import Button from "@web/components/Button/Button";
import { LineIcon } from "@web/components/Icon/LineIcon";
import { Page } from "@web/components/Layout/Page";
import { PageHeader } from "@web/components/Layout/PageHeader";
import { PageTitle } from "@web/components/Layout/PageTitle";
import { EmptyState } from "@web/components/Lists/EmptyState";
import { RemoteView } from "@web/components/Lists/RemoteView";
import { Row } from "@web/components/Lists/Row";
import { Notice } from "@web/components/Notice/Notice";
import { Section } from "@web/components/Settings/Section";
import { formatMoney, formatMonth } from "@web/format";
import { useAction } from "@web/hooks/useAction";
import { useRemote } from "@web/hooks/useRemote";
import { touch, useLive } from "@web/live/events";
import path from "@web/routes/path";
import { type FC, useState } from "react";
import { Link } from "react-router-dom";

const RATES = 3;

type Dialog = "rate" | "charge" | ExtraChargeResponse;

const BillingSettingsPage: FC = () => {
  const [dialog, setDialog] = useState<Dialog>();
  const { isRunning, error, run } = useAction();
  const live = useLive("bills");
  const rates = useRemote("rates", fetchRates, live);
  const charges = useRemote("charges", fetchCharges, live);
  const terms = useRemote("terms", fetchTerms, live);
  const currency = rates.data?.[0]?.currency ?? CURRENCY;
  const close = () => setDialog(undefined);
  return (
    <Page>
      <PageTitle page="Billing Settings" />
      <Link
        to={path.bills}
        className="-ml-2 mb-2 inline-flex h-10 items-center gap-1.5 rounded-md px-2 font-medium text-muted hover:bg-hover lg:h-8"
      >
        <LineIcon name="back" className="size-4" />
        Billing
      </Link>
      <PageHeader title="Billing Settings" />
      <div className="flex max-w-2xl flex-col gap-8">
        <Section title="Maintenance Rate">
          <RemoteView remote={rates}>
            {(found) =>
              found.length === 0 ? (
                <EmptyState title="No Rate Yet" />
              ) : (
                <ul className="divide-y divide-line">
                  {found.slice(0, RATES).map((rate) => (
                    <Row
                      key={rate.month}
                      title={`${formatMoney(rate.price, rate.currency)} for Each Square Foot`}
                      detail={`From ${formatMonth(rate.month)}`}
                    />
                  ))}
                </ul>
              )
            }
          </RemoteView>
          <Button className="self-start" disabled={!rates.data} onClick={() => setDialog("rate")}>
            Set Rate
          </Button>
        </Section>
        <Section title="Extra Charges">
          <RemoteView remote={charges}>
            {(found) =>
              found.length === 0 ? (
                <EmptyState title="No Extra Charges" />
              ) : (
                <ul className="divide-y divide-line">
                  {found.map((charge) => (
                    <Row
                      key={charge.id}
                      title={charge.name}
                      detail={BASES[charge.basis]}
                      end={
                        <>
                          <span className="font-medium">{formatMoney(charge.price, currency)}</span>
                          <Button variant="secondary" onClick={() => setDialog(charge)}>
                            Edit
                            <span className="sr-only"> {charge.name}</span>
                          </Button>
                          <Button
                            variant="icon"
                            aria-label={`Remove ${charge.name}`}
                            disabled={isRunning}
                            onClick={async () => {
                              await run(() => deleteCharge(charge.id));
                              touch("bills");
                            }}
                          >
                            <LineIcon name="trash" className="size-4" />
                          </Button>
                        </>
                      }
                    />
                  ))}
                </ul>
              )
            }
          </RemoteView>
          {error && <Notice tone="error">{error}</Notice>}
          <Button
            variant="secondary"
            className="self-start"
            disabled={!rates.data}
            onClick={() => setDialog("charge")}
          >
            Add Charge
          </Button>
        </Section>
        <Section title="Due Dates and Reminders">
          {rates.data && (
            <RemoteView remote={terms}>
              {(found) => (
                <TermsForm
                  key={JSON.stringify([found, currency])}
                  terms={found}
                  currency={currency}
                />
              )}
            </RemoteView>
          )}
        </Section>
        <Section title="Payments">
          <p className="text-muted">
            Residents pay the office as they do today, and the office marks the bills as paid. The
            app takes no payments.
          </p>
        </Section>
      </div>
      {dialog === "rate" && <RateDialog latest={rates.data?.[0]} onClose={close} />}
      {dialog && dialog !== "rate" && (
        <ChargeDialog
          charge={dialog === "charge" ? undefined : dialog}
          currency={currency}
          onClose={close}
        />
      )}
    </Page>
  );
};

export default BillingSettingsPage;
