import Button from "@web/components/Button/Button";
import { RecoveryKey } from "@web/components/Encryption/RecoveryKey";
import { Field } from "@web/components/Form/Field";
import { Loading } from "@web/components/Lists/Loading";
import { Notice } from "@web/components/Notice/Notice";
import { announceKey } from "@web/encryption/conversations";
import { newRecoveryKey, startVault } from "@web/encryption/vault";
import { useAction } from "@web/hooks/useAction";
import { useRemote } from "@web/hooks/useRemote";
import { touch } from "@web/live/events";
import { useSession } from "@web/session/context";
import { type FC, useState } from "react";

/** Makes the key that messages need. Until then neighbors cannot write to this person. */
export const SetUpForm: FC = () => {
  const { user } = useSession();
  const { data: recoveryKey } = useRemote("recovery-key", newRecoveryKey);
  const [isSaved, setIsSaved] = useState(false);
  const [password, setPassword] = useState("");
  const { isRunning, error, run } = useAction();

  if (!recoveryKey) {
    return <Loading />;
  }
  return (
    <form
      className="flex max-w-md flex-col gap-4"
      onSubmit={(event) => {
        event.preventDefault();
        run(async () => {
          await startVault(user.username, password, recoveryKey);
          await announceKey();
          touch("messages");
        });
      }}
    >
      <h2 className="section-heading">Set Up Messages</h2>
      <p>
        Only you and the neighbor you write to can read your messages. The administrators and the
        server cannot.
      </p>
      <RecoveryKey value={recoveryKey} isSaved={isSaved} onSaved={setIsSaved} />
      <Field
        label="Password"
        type="password"
        autoComplete="current-password"
        required
        value={password}
        onChange={(event) => setPassword(event.target.value)}
      />
      {error && <Notice tone="error">{error}</Notice>}
      <Button type="submit" className="self-start" disabled={isRunning || !isSaved}>
        {isRunning ? "Setting Up" : "Set Up Messages"}
      </Button>
    </form>
  );
};
