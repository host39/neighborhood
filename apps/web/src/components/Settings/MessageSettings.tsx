import Button from "@web/components/Button/Button";
import { MessagesGate } from "@web/components/Encryption/MessagesGate";
import { RecoveryKeyDialog } from "@web/components/Encryption/RecoveryKeyDialog";
import { Switch } from "@web/components/Form/Switch";
import { Notice } from "@web/components/Notice/Notice";
import { Section } from "@web/components/Settings/Section";
import { ownCode } from "@web/encryption/conversations";
import { setKept, useVault } from "@web/encryption/vault";
import { useAction } from "@web/hooks/useAction";
import { useRemote } from "@web/hooks/useRemote";
import { type FC, useState } from "react";

const Unlocked: FC = () => {
  const { isKept } = useVault();
  const { data: code } = useRemote("own-code", ownCode);
  const [isReplacing, setIsReplacing] = useState(false);
  const { isRunning, error, run } = useAction();
  return (
    <>
      <Switch
        label="Keep Unlocked in This Browser"
        detail="Off, messages ask for your password when you open the app again."
        isOn={isKept}
        disabled={isRunning}
        onChange={(next) => run(() => setKept(next))}
      />
      {error && <Notice tone="error">{error}</Notice>}
      <div>
        <h3 className="field-label">Your Code</h3>
        <output className="mt-1 block font-mono text-[15px] leading-7 tabular-nums select-all">
          {code ?? "…"}
        </output>
        <p className="text-xs text-muted">
          Neighbors compare it to be sure that they write to you.
        </p>
      </div>
      <Button variant="secondary" className="self-start" onClick={() => setIsReplacing(true)}>
        New Recovery Key
      </Button>
      {isReplacing && <RecoveryKeyDialog onClose={() => setIsReplacing(false)} />}
    </>
  );
};

export const MessageSettings: FC = () => (
  <Section title="Messages">
    <MessagesGate>
      <Unlocked />
    </MessagesGate>
  </Section>
);
