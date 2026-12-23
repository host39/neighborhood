import type { GateRules } from "@neighborhood/contracts";
import { setGateRules } from "@web/api/routes/gate-desk";
import { Select } from "@web/components/Form/Select";
import { Switch } from "@web/components/Form/Switch";
import { Notice } from "@web/components/Notice/Notice";
import { useAction } from "@web/hooks/useAction";
import { type FC, useState } from "react";

const WAITS = [1, 2, 3, 5, 10].map((minutes) => ({
  value: String(minutes),
  label: minutes === 1 ? "1 Minute" : `${minutes} Minutes`,
}));

/** How the gate asks residents. A change counts at once. */
export const RulesForm: FC<{ rules: GateRules }> = ({ rules: saved }) => {
  const [rules, setRules] = useState(saved);
  const { isRunning, error, run } = useAction();
  const change = async (next: Partial<GateRules>) => {
    const changed = { ...rules, ...next };
    if (await run(() => setGateRules(changed))) {
      setRules(changed);
    }
  };
  return (
    <div className="flex flex-col gap-3">
      <div className="divide-y divide-line">
        <Switch
          label="Ask Owners Who Live Elsewhere"
          detail="Everybody asked gets the question, and the first answer counts."
          isOn={rules.askAbsentOwners}
          disabled={isRunning}
          onChange={(askAbsentOwners) => change({ askAbsentOwners })}
        />
        <Switch
          label="Allow Leave at Gate"
          detail="Residents can have a delivery kept by the gate."
          isOn={rules.leaveAtGate}
          disabled={isRunning}
          onChange={(leaveAtGate) => change({ leaveAtGate })}
        />
      </div>
      <Select
        label="Ring Again if Nobody Answers In"
        className="field-input max-w-48"
        options={WAITS}
        disabled={isRunning}
        value={String(rules.callAfter)}
        onChange={(event) => change({ callAfter: Number(event.target.value) })}
      />
      {error && <Notice tone="error">{error}</Notice>}
    </div>
  );
};
