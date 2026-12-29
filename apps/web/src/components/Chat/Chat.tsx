import type { MessageResponse } from "@neighborhood/contracts";
import { fetchMessages, readMessages } from "@web/api/routes/community";
import Button from "@web/components/Button/Button";
import { Composer } from "@web/components/Chat/Composer";
import { EmptyState } from "@web/components/Lists/EmptyState";
import { RemoteView } from "@web/components/Lists/RemoteView";
import { formatDay, formatTime } from "@web/format";
import { useList } from "@web/hooks/useList";
import { touch, useLive } from "@web/live/events";
import { log } from "@web/logging";
import { type FC, useEffect, useRef } from "react";

type ChatProps = {
  userId: string;
  name: string;
  /** The neighbor takes messages from this person. */
  accepts: boolean;
};

const Bubble: FC<{ message: MessageResponse; isMine: boolean }> = ({ message, isMine }) => (
  <li
    className={`max-w-[85%] rounded-xl px-3 py-2 ${
      isMine ? "self-end bg-accent-soft" : "self-start bg-side dark:bg-surface"
    }`}
  >
    <p className="break-words whitespace-pre-wrap">{message.body}</p>
    <p className="mt-0.5 text-xs text-muted">
      <span className="sr-only">{isMine ? "You, " : "Them, "}</span>
      {formatTime(message.createdAt)}
      {isMine && message.readAt && ", Read"}
    </p>
  </li>
);

/** Messages with one neighbor. */
export const Chat: FC<ChatProps> = ({ userId, name, accepts }) => {
  const end = useRef<HTMLDivElement>(null);
  const live = useLive("messages");
  const list = useList(userId, (wanted, signal) => fetchMessages(userId, wanted, signal), live);
  const messages = list.data?.items;
  const newest = messages?.[0]?.id;
  const hasUnread = messages?.some(({ senderId, readAt }) => senderId === userId && !readAt);

  // biome-ignore lint/correctness/useExhaustiveDependencies: a new message moves the end.
  useEffect(() => {
    end.current?.scrollIntoView({ block: "nearest" });
  }, [newest]);

  useEffect(() => {
    if (hasUnread) {
      readMessages(userId).then(
        () => touch("messages"),
        (reason: unknown) => log("warn", "web.messages.read.failed", { reason: String(reason) })
      );
    }
  }, [hasUnread, userId]);

  return (
    <RemoteView remote={list}>
      {({ items }) => (
        <div className="flex min-h-0 flex-1 flex-col gap-3">
          <div className="flex min-h-0 flex-1 flex-col overflow-y-auto">
            {list.showMore && (
              <Button variant="secondary" className="self-center" onClick={list.showMore}>
                Show Earlier Messages
              </Button>
            )}
            {items.length === 0 && accepts && <EmptyState title="No Messages Yet" />}
            <ol aria-live="polite" className="mt-auto flex flex-col gap-2 pt-3">
              {items.toReversed().map((message, index, all) => (
                <Message
                  key={message.id}
                  message={message}
                  previous={all[index - 1]}
                  isMine={message.senderId !== userId}
                />
              ))}
            </ol>
            <div ref={end} />
          </div>
          {accepts && <Composer key={userId} userId={userId} name={name} />}
        </div>
      )}
    </RemoteView>
  );
};

type MessageProps = { message: MessageResponse; previous?: MessageResponse; isMine: boolean };

const Message: FC<MessageProps> = ({ message, previous, isMine }) => {
  const day = formatDay(message.createdAt);
  const isNewDay = !previous || formatDay(previous.createdAt) !== day;
  return (
    <>
      {isNewDay && <li className="self-center text-xs font-medium text-muted">{day}</li>}
      <Bubble message={message} isMine={isMine} />
    </>
  );
};
