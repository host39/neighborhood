import type { AmenityResponse } from "@neighborhood/contracts";
import { createAmenity, updateAmenity } from "@web/api/routes/amenities";
import { Field } from "@web/components/Form/Field";
import { TextArea } from "@web/components/Form/TextArea";
import { FormDialog } from "@web/components/Modal/FormDialog";
import { touch } from "@web/live/events";
import { type FC, useState } from "react";

type AmenityDialogProps = {
  /** The one to change. Without it the dialog adds one. */
  amenity?: AmenityResponse;
  onClose: () => void;
};

export const AmenityDialog: FC<AmenityDialogProps> = ({ amenity, onClose }) => {
  const [name, setName] = useState(amenity?.name ?? "");
  const [description, setDescription] = useState(amenity?.description ?? "");
  const submit = async () => {
    const body = { name: name.trim(), description: description.trim() };
    await (amenity ? updateAmenity(amenity.id, body) : createAmenity(body));
    touch("reservations");
  };
  return (
    <FormDialog
      title={amenity ? "Edit Amenity" : "Add Amenity"}
      action={amenity ? "Save" : "Add Amenity"}
      onSubmit={submit}
      onClose={onClose}
    >
      <Field
        label="Name"
        required
        maxLength={80}
        data-focus
        value={name}
        onChange={(event) => setName(event.target.value)}
      />
      <TextArea
        label="Description"
        maxLength={2000}
        value={description}
        onChange={(event) => setDescription(event.target.value)}
      />
    </FormDialog>
  );
};
