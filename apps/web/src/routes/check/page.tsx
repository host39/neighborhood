import type { PassCheckResponse } from "@neighborhood/contracts";
import { admitPass, checkPass } from "@web/api/routes/gate";
import Button from "@web/components/Button/Button";
import { Field } from "@web/components/Form/Field";
import { Page } from "@web/components/Layout/Page";
import { PageHeader } from "@web/components/Layout/PageHeader";
import { PageTitle } from "@web/components/Layout/PageTitle";
import { Notice } from "@web/components/Notice/Notice";
import { formatSpan, formatWeekly, KIND_LABELS, REFUSAL_LABELS } from "@web/format";
import { useAction } from "@web/hooks/useAction";
import { touch } from "@web/live/events";
import { type FC, useRef, useState } from "react";

type Result = PassCheckResponse & { isIn: boolean };

const ResultCard: FC<{ result: Result }> = ({ result: { pass, allowed, refusal, isIn } }) => (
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
        <p className="text-lg font-medium break-words">{pass.visitorName}</p>
        <p>
          {KIND_LABELS[pass.kind]} for {pass.householdLabel}
        </p>
        <p className="text-muted">
          {pass.weekly ? formatWeekly(pass.weekly) : formatSpan(pass.validFrom, pass.validUntil)}
        </p>
      </div>
    )}
  </div>
);

const CheckPage: FC = () => {
  const [code, setCode] = useState("");
  const [result, setResult] = useState<Result>();
  const input = useRef<HTMLDivElement>(null);
  const { isRunning, error, run } = useAction();

  const startOver = () => {
    setCode("");
    setResult(undefined);
    input.current?.querySelector("input")?.focus();
  };

  return (
    <Page>
      <PageTitle page="Check a Pass" />
      <PageHeader title="Check a Pass" />
      <div className="flex max-w-md flex-col gap-4">
        <form
          className="flex flex-col gap-4"
          onSubmit={(event) => {
            event.preventDefault();
            run(async () => setResult({ ...(await checkPass(code)), isIn: false }));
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
                setResult(undefined);
              }}
            />
          </div>
          {!result && (
            <Button type="submit" disabled={isRunning}>
              Check
            </Button>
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
                      const answer = await admitPass(code);
                      setResult({ ...answer, isIn: answer.allowed });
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
    </Page>
  );
};

export default CheckPage;
