import { createPost } from "@web/api/routes/community";
import { Field } from "@web/components/Form/Field";
import { Switch } from "@web/components/Form/Switch";
import { TextArea } from "@web/components/Form/TextArea";
import { FormDialog } from "@web/components/Modal/FormDialog";
import { touch } from "@web/live/events";
import { useSession } from "@web/session/context";
import { type FC, useState } from "react";

export const PostDialog: FC<{ onClose: () => void }> = ({ onClose }) => {
  const { isAdministrator } = useSession();
  const [title, setTitle] = useState("");
  const [body, setBody] = useState("");
  const [isAnnouncement, setIsAnnouncement] = useState(isAdministrator);
  return (
    <FormDialog
      title="New Post"
      action="Publish"
      onSubmit={async () => {
        await createPost({ title: title.trim(), body: body.trim(), announcement: isAnnouncement });
        touch("posts");
      }}
      onClose={onClose}
    >
      <Field
        label="Title"
        required
        maxLength={120}
        data-focus
        value={title}
        onChange={(event) => setTitle(event.target.value)}
      />
      <TextArea
        label="Text"
        required
        maxLength={5000}
        rows={6}
        value={body}
        onChange={(event) => setBody(event.target.value)}
      />
      {isAdministrator ? (
        <Switch
          label="Announcement"
          detail={isAnnouncement ? "Everybody is told." : "Only neighbors who follow you are told."}
          isOn={isAnnouncement}
          onChange={setIsAnnouncement}
        />
      ) : (
        <p className="text-xs text-muted">Only neighbors who follow you are told.</p>
      )}
    </FormDialog>
  );
};
