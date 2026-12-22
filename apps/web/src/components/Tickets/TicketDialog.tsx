import { openTicket } from "@web/api/routes/tickets";
import { Field } from "@web/components/Form/Field";
import { HomeSelect } from "@web/components/Form/HomeSelect";
import { TextArea } from "@web/components/Form/TextArea";
import { FormDialog } from "@web/components/Modal/FormDialog";
import { touch } from "@web/live/events";
import { useSession } from "@web/session/context";
import { type FC, useState } from "react";

export const TicketDialog: FC<{ onClose: () => void }> = ({ onClose }) => {
  const { homes } = useSession();
  const [householdId, setHouseholdId] = useState(homes[0]?.id ?? "");
  const [title, setTitle] = useState("");
  const [body, setBody] = useState("");
  return (
    <FormDialog
      title="New Ticket"
      action="Open Ticket"
      onSubmit={async () => {
        await openTicket({ householdId, title: title.trim(), body: body.trim() });
        touch("tickets");
      }}
      onClose={onClose}
    >
      <HomeSelect value={householdId} onChange={setHouseholdId} />
      <Field
        label="Title"
        required
        maxLength={120}
        data-focus
        value={title}
        onChange={(event) => setTitle(event.target.value)}
      />
      <TextArea
        label="What Is Wrong"
        required
        maxLength={5000}
        value={body}
        onChange={(event) => setBody(event.target.value)}
      />
      <p className="text-xs text-muted">Only you and the administrators see it.</p>
    </FormDialog>
  );
};
