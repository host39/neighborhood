import type { GateResponse } from "@neighborhood/contracts";
import { createGate, updateGate } from "@web/api/routes/gate-desk";
import { Field } from "@web/components/Form/Field";
import { FormDialog } from "@web/components/Modal/FormDialog";
import { touch } from "@web/live/events";
import { type FC, useState } from "react";

type GateDialogProps = {
  /** Absent for a new one. */
  gate?: GateResponse;
  onClose: () => void;
};

export const GateDialog: FC<GateDialogProps> = ({ gate, onClose }) => {
  const [name, setName] = useState(gate?.name ?? "");
  return (
    <FormDialog
      title={gate ? "Rename Gate" : "Add Gate"}
      action="Save"
      onSubmit={async () => {
        await (gate ? updateGate(gate.id, { name }) : createGate(name));
        touch("visitors");
      }}
      onClose={onClose}
    >
      <Field
        label="Name"
        required
        maxLength={40}
        placeholder="Main Gate"
        data-focus
        value={name}
        onChange={(event) => setName(event.target.value)}
      />
    </FormDialog>
  );
};
