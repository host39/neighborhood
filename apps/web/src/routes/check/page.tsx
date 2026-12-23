import type { PassCheckResponse } from "@neighborhood/contracts";
import { admitPass, checkPass } from "@web/api/routes/gate";
import Button from "@web/components/Button/Button";
import { Field } from "@web/components/Form/Field";
import { GatePicker } from "@web/components/Gate/GatePicker";
import { ScanDialog } from "@web/components/Gate/ScanDialog";
import { useGate } from "@web/components/Gate/useGate";
import { Warning } from "@web/components/Gate/Warning";
import { LineIcon } from "@web/components/Icon/LineIcon";
import { Page } from "@web/components/Layout/Page";
import { PageHeader } from "@web/components/Layout/PageHeader";
import { PageTitle } from "@web/components/Layout/PageTitle";
import { Notice } from "@web/components/Notice/Notice";
import { formatParty, formatSpan, formatWeekly, KIND_LABELS, REFUSAL_LABELS } from "@web/format";
import { useAction } from "@web/hooks/useAction";
import { touch } from "@web/live/events";
import { type FC, useRef, useState } from "react";

type Result = PassCheckResponse & { code: string; isIn: boolean };

const ResultCard: FC<{ result: Result }> = ({
  result: { pass, allowed, refusal, warning, isIn },
}) => (
  <div
    role="status"
    className={`rounded-[10px] border-2 p-4 ${allowed ? "border-accent" : "border-danger"}`}
  >
    <h2 className={`text-lg font-semibold ${allowed ? "text-accent-ink" : "text-danger"}`}>
      {allowed ? (isIn ? "Came In" : "This Pass Is Good") : "Do Not Let In"}
    </h2>
    {refusal && <p>{REFUSAL_LABELS[refusal]}</p>}
    {pass && (
      <div className="mt-3 border-t border-line pt-3">
        <p className="text-lg font-medium break-words">
          {formatParty(pass.visitorName, pass.people)}
        </p>
        <p>
          {KIND_LABELS[pass.kind]} for {pass.householdLabel}
          {pass.vehicle && `, ${pass.vehicle}`}
        </p>
        <p className="text-muted">
          {pass.weekly ? formatWeekly(pass.weekly) : formatSpan(pass.validFrom, pass.validUntil)}
        </p>
      </div>
    )}
    {warning && (
      <div className="mt-3">
        <Warning reason={warning} />
      </div>
    )}
  </div>
);

const CheckPage: FC = () => {
  const [code, setCode] = useState("");
  const [latest, setLatest] = useState<Result>();
  // An answer that comes after somebody typed another code is about another visitor.
  const result = latest?.code === code ? latest : undefined;
  const [isScanning, setIsScanning] = useState(false);
  const gate = useGate();
  const input = useRef<HTMLDivElement>(null);
  const { isRunning, error, run } = useAction();

  const startOver = () => {
    setCode("");
    setLatest(undefined);
    input.current?.querySelector("input")?.focus();
  };

  const check = (typed: string) =>
    run(async () => setLatest({ ...(await checkPass(typed)), code: typed, isIn: false }));

  return (
    <Page>
      <PageTitle page="Check a Pass" />
      <PageHeader title="Check a Pass" actions={<GatePicker gate={gate} />} />
      <div className="flex max-w-md flex-col gap-4">
        <form
          className="flex flex-col gap-4"
          onSubmit={(event) => {
            event.preventDefault();
            check(code);
          }}
        >
          <div ref={input} className="[&_input]:h-14 [&_input]:font-mono [&_input]:text-2xl">
            <Field
              label="Code"
              required
              autoFocus
              autoComplete="off"
              autoCapitalize="characters"
              spellCheck={false}
              value={code}
              onChange={(event) => {
                setCode(event.target.value.toUpperCase());
                setLatest(undefined);
              }}
            />
          </div>
          {!result && (
            <div className="flex gap-2 *:flex-1">
              <Button variant="secondary" onClick={() => setIsScanning(true)}>
                <LineIcon name="camera" className="size-4" />
                Scan QR Code
              </Button>
              <Button type="submit" disabled={isRunning}>
                Check
              </Button>
            </div>
          )}
        </form>
        {error && <Notice tone="error">{error}</Notice>}
        {result && (
          <>
            <ResultCard result={result} />
            <div className="flex gap-2 *:flex-1">
              <Button variant="secondary" onClick={startOver}>
                Next Visitor
              </Button>
              {result.allowed && !result.isIn && (
                <Button
                  disabled={isRunning}
                  onClick={() =>
                    run(async () => {
                      const answer = await admitPass({ code, gateId: gate.gateId });
                      setLatest({ ...answer, code, isIn: answer.allowed });
                      touch("visitors");
                    })
                  }
                >
                  Let In
                </Button>
              )}
            </div>
          </>
        )}
      </div>
      {isScanning && (
        <ScanDialog
          onCode={(scanned) => {
            setIsScanning(false);
            setCode(scanned);
            check(scanned);
          }}
          onClose={() => setIsScanning(false)}
        />
      )}
    </Page>
  );
};

export default CheckPage;
