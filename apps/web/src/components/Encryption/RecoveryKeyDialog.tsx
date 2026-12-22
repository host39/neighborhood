import { RecoveryKey } from "@web/components/Encryption/RecoveryKey";
import { Loading } from "@web/components/Lists/Loading";
import { FormDialog } from "@web/components/Modal/FormDialog";
import { newRecoveryKey, replaceRecoveryKey } from "@web/encryption/vault";
import { useRemote } from "@web/hooks/useRemote";
import { type FC, useState } from "react";

/** Replaces the recovery key. The earlier one stops working. */
export const RecoveryKeyDialog: FC<{ onClose: () => void }> = ({ onClose }) => {
  const { data: value } = useRemote("recovery-key", newRecoveryKey);
  const [isSaved, setIsSaved] = useState(false);
  return (
    <FormDialog
      title="New Recovery Key"
      action="Replace Recovery Key"
      isReady={isSaved}
      onSubmit={async () => value && replaceRecoveryKey(value)}
      onClose={onClose}
    >
      {value ? <RecoveryKey value={value} isSaved={isSaved} onSaved={setIsSaved} /> : <Loading />}
    </FormDialog>
  );
};
