import { describeError } from "@web/api/client";
import { LineIcon } from "@web/components/Icon/LineIcon";
import { Notice } from "@web/components/Notice/Notice";
import { sendText } from "@web/encryption/conversations";
import { touch } from "@web/live/events";
import { type FC, type FormEvent, useState } from "react";

const TEXT_MAX = 2_000;

type ComposerProps = {
  userId: string;
  name: string;
  /** The group of the newest message. */
  latestGroup?: string;
};

export const Composer: FC<ComposerProps> = ({ userId, name, latestGroup }) => {
  const [text, setText] = useState("");
  const [isSending, setIsSending] = useState(false);
  const [error, setError] = useState<string>();

  const submit = async (event?: FormEvent) => {
    event?.preventDefault();
    const written = text.trim();
    if (!written || isSending) {
      return;
    }
    setIsSending(true);
    setError(undefined);
    try {
      await sendText(userId, written, latestGroup);
      setText("");
    } catch (reason) {
      setError(describeError(reason));
    }
    // A refusal can come from a key that changed, which the conversation then shows.
    touch("messages");
    setIsSending(false);
  };

  return (
    <form onSubmit={submit} className="flex flex-col gap-2">
      {error && <Notice tone="error">{error}</Notice>}
      <div className="flex items-end gap-2">
        <textarea
          aria-label={`Message to ${name}`}
          rows={1}
          maxLength={TEXT_MAX}
          className="field-input h-auto max-h-40 min-h-11 flex-1 resize-none py-2.5 [field-sizing:content] sm:h-auto"
          value={text}
          onChange={(event) => setText(event.target.value)}
          onKeyDown={(event) => {
            const hasKeyboard = window.matchMedia("(pointer: fine)").matches;
            if (
              event.key === "Enter" &&
              !event.shiftKey &&
              !event.nativeEvent.isComposing &&
              hasKeyboard
            ) {
              submit(event);
            }
          }}
        />
        <button
          type="submit"
          aria-label="Send"
          disabled={isSending || !text.trim()}
          className="flex size-11 shrink-0 items-center justify-center rounded-full bg-accent text-on-accent disabled:opacity-60"
        >
          <LineIcon name="send" />
        </button>
      </div>
    </form>
  );
};
