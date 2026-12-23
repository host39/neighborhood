import type { TicketCategory } from "@neighborhood/contracts";
import { openTicket } from "@web/api/routes/tickets";
import { Field } from "@web/components/Form/Field";
import { HomeSelect } from "@web/components/Form/HomeSelect";
import { Select } from "@web/components/Form/Select";
import { Switch } from "@web/components/Form/Switch";
import { TextArea } from "@web/components/Form/TextArea";
import { FormDialog } from "@web/components/Modal/FormDialog";
import { CATEGORY_OPTIONS } from "@web/components/Tickets/status";
import { touch } from "@web/live/events";
import { useSession } from "@web/session/context";
import { type FC, useState } from "react";

export const TicketDialog: FC<{ onClose: () => void }> = ({ onClose }) => {
  const { homes } = useSession();
  const [householdId, setHouseholdId] = useState(homes[0]?.id ?? "");
  const [category, setCategory] = useState<TicketCategory>("other");
  const [isUrgent, setIsUrgent] = useState(false);
  const [title, setTitle] = useState("");
  const [body, setBody] = useState("");
  return (
    <FormDialog
      title="New Ticket"
      action="Open Ticket"
      onSubmit={async () => {
        await openTicket({
          householdId,
          category,
          urgent: isUrgent,
          title: title.trim(),
          body: body.trim(),
        });
        touch("tickets");
      }}
      onClose={onClose}
    >
      <HomeSelect value={householdId} onChange={setHouseholdId} />
      <Select
        label="What It Is About"
        options={CATEGORY_OPTIONS}
        value={category}
        onChange={(event) => setCategory(event.target.value as TicketCategory)}
      />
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
      <Switch
        label="Urgent"
        detail="Somebody is stuck or in danger, or water or power is out."
        isOn={isUrgent}
        onChange={setIsUrgent}
      />
      <p className="text-xs text-muted">
        Only you, the committee and whoever repairs it see the ticket.
      </p>
    </FormDialog>
  );
};
