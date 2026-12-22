import Button from "@web/components/Button/Button";
import { Field } from "@web/components/Form/Field";
import { Notice } from "@web/components/Notice/Notice";
import { setKept, unlockWithPassword, unlockWithRecoveryKey } from "@web/encryption/vault";
import { useAction } from "@web/hooks/useAction";
import { useSession } from "@web/session/context";
import { type FC, useState } from "react";

export const UnlockForm: FC = () => {
  const { user } = useSession();
  const [usesRecoveryKey, setUsesRecoveryKey] = useState(false);
  const [secret, setSecret] = useState("");
  const [keeps, setKeeps] = useState(false);
  const { isRunning, error, run } = useAction();

  return (
    <form
      className="flex max-w-md flex-col gap-4"
      onSubmit={(event) => {
        event.preventDefault();
        run(async () => {
          await (usesRecoveryKey
            ? unlockWithRecoveryKey(secret)
            : unlockWithPassword(user.username, secret));
          if (keeps) {
            await setKept(true);
          }
        });
      }}
    >
      <h2 className="section-heading">Unlock Your Messages</h2>
      {usesRecoveryKey ? (
        <Field
          key="recovery"
          label="Recovery Key"
          hint="Without it and your password, only a new account can use messages again."
          autoComplete="off"
          autoCapitalize="characters"
          spellCheck={false}
          required
          autoFocus
          value={secret}
          onChange={(event) => setSecret(event.target.value)}
        />
      ) : (
        <Field
          key="password"
          label="Password"
          type="password"
          autoComplete="current-password"
          required
          value={secret}
          onChange={(event) => setSecret(event.target.value)}
        />
      )}
      <label className="flex min-h-11 items-center gap-2.5 sm:min-h-0">
        <input
          type="checkbox"
          className="size-4 accent-accent"
          checked={keeps}
          onChange={(event) => setKeeps(event.target.checked)}
        />
        Keep unlocked in this browser
      </label>
      {error && <Notice tone="error">{error}</Notice>}
      <div className="flex flex-wrap gap-2">
        <Button type="submit" disabled={isRunning}>
          {isRunning ? "Unlocking" : "Unlock"}
        </Button>
        <Button
          variant="secondary"
          onClick={() => {
            setSecret("");
            setUsesRecoveryKey((uses) => !uses);
          }}
        >
          {usesRecoveryKey ? "Use the Password" : "Use the Recovery Key"}
        </Button>
      </div>
    </form>
  );
};
