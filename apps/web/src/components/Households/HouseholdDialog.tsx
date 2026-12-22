import type { HouseholdResponse } from "@neighborhood/contracts";
import { createHousehold, updateHousehold } from "@web/api/routes/households";
import { Field } from "@web/components/Form/Field";
import { FormDialog } from "@web/components/Modal/FormDialog";
import { type FC, useState } from "react";

type HouseholdDialogProps = {
  /** The one to change. Without it the dialog adds one. */
  household?: HouseholdResponse;
  onSaved: () => void;
  onClose: () => void;
};

export const HouseholdDialog: FC<HouseholdDialogProps> = ({ household, onSaved, onClose }) => {
  const [label, setLabel] = useState(household?.label ?? "");
  const [area, setArea] = useState(household ? String(household.area) : "");
  const submit = async () => {
    const body = { label: label.trim(), area: Number(area) };
    await (household ? updateHousehold(household.id, body) : createHousehold(body));
    onSaved();
  };
  return (
    <FormDialog
      title={household ? "Edit Household" : "Add Household"}
      action={household ? "Save" : "Add Household"}
      onSubmit={submit}
      onClose={onClose}
    >
      <Field
        label="Home"
        placeholder="B-204"
        required
        maxLength={40}
        data-focus
        value={label}
        onChange={(event) => setLabel(event.target.value)}
      />
      <Field
        label="Floor Area in Square Feet"
        type="number"
        min={1}
        max={1000000}
        required
        value={area}
        onChange={(event) => setArea(event.target.value)}
      />
    </FormDialog>
  );
};
