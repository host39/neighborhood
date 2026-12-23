import { addToWatchList } from "@web/api/routes/gate-desk";
import { Field } from "@web/components/Form/Field";
import { FormDialog } from "@web/components/Modal/FormDialog";
import { touch } from "@web/live/events";
import { type FC, useState } from "react";

type WatchDialogProps = {
  /** Who it is about, when they stand at the gate already. */
  visitor?: { visitorName: string; phone: string | null };
  onClose: () => void;
};

export const WatchDialog: FC<WatchDialogProps> = ({ visitor, onClose }) => {
  const [name, setName] = useState(visitor?.visitorName ?? "");
  const [phone, setPhone] = useState(visitor?.phone ?? "");
  const [reason, setReason] = useState("");
  return (
    <FormDialog
      title="Add to Watch List"
      action="Add"
      onSubmit={async () => {
        await addToWatchList({ name: name.trim(), phone: phone.trim() || undefined, reason });
        touch("visitors");
      }}
      onClose={onClose}
    >
      <Field
        label="Name"
        required
        maxLength={80}
        autoComplete="off"
        value={name}
        onChange={(event) => setName(event.target.value)}
      />
      <Field
        label="Phone"
        type="tel"
        maxLength={24}
        autoComplete="off"
        value={phone}
        onChange={(event) => setPhone(event.target.value)}
      />
      <Field
        label="Reason"
        hint="Gate staff read this when somebody with this name or number comes. Residents do not."
        required
        maxLength={200}
        autoComplete="off"
        value={reason}
        onChange={(event) => setReason(event.target.value)}
      />
    </FormDialog>
  );
};
