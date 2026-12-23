import { fetchMessages, readMessages } from "@web/api/routes/community";
import Button from "@web/components/Button/Button";
import { CodeDialog } from "@web/components/Chat/CodeDialog";
import { Composer } from "@web/components/Chat/Composer";
import { EmptyState } from "@web/components/Lists/EmptyState";
import { RemoteView } from "@web/components/Lists/RemoteView";
import { Notice } from "@web/components/Notice/Notice";
import { type OpenedMessage, type Peer, readConversation } from "@web/encryption/conversations";
import { formatDay, formatTime } from "@web/format";
import { useList } from "@web/hooks/useList";
import { MINUTE_MS, useTicks } from "@web/hooks/useTicks";
import { touch, useLive } from "@web/live/events";
import { log } from "@web/logging";
import { type FC, useEffect, useRef, useState } from "react";

type ChatProps = {
  userId: string;
  name: string;
  /** The neighbor takes messages from this person. */
  accepts: boolean;
};

const Bubble: FC<{ message: OpenedMessage; isMine: boolean }> = ({ message, isMine }) => (
  <li
    className={`max-w-[85%] rounded-xl px-3 py-2 ${
      isMine ? "self-end bg-accent-soft" : "self-start bg-side dark:bg-surface"
    }`}
  >
    {message.text === undefined ? (
      <p className="text-muted italic">{message.problem}</p>
    ) : (
      <p className="break-words whitespace-pre-wrap">{message.text}</p>
    )}
    <p className="mt-0.5 text-xs text-muted">
      <span className="sr-only">{isMine ? "You, " : "Them, "}</span>
      {formatTime(message.createdAt)}
      {isMine && message.readAt && ", Read"}
    </p>
  </li>
);

const PeerNotice: FC<{ name: string; peer?: Peer; onCompare: () => void }> = ({
  name,
  peer,
  onCompare,
}) => {
  if (!peer) {
    return <Notice tone="info">{name} has not set up messages yet.</Notice>;
  }
  if (peer.familiarity === "changed") {
    return (
      <Notice
        tone="warning"
        actions={
          <Button variant="secondary" onClick={onCompare}>
            Check the New Key
          </Button>
        }
      >
        The key of {name} changed. You can write again once you accept the new one.
      </Notice>
    );
  }
  return (
    <button
      type="button"
      className="group min-h-11 self-start text-left text-xs text-muted sm:min-h-0"
      onClick={onCompare}
    >
      {peer.familiarity === "verified"
        ? "End-to-end encrypted, and you compared the codes. "
        : "End-to-end encrypted. "}
      <span className="font-medium text-accent-ink group-hover:underline">
        {peer.familiarity === "verified" ? "Show Codes" : "Compare Codes"}
      </span>
    </button>
  );
};

/** Messages with one neighbor. They are opened on this device. */
export const Chat: FC<ChatProps> = ({ userId, name, accepts }) => {
  const [isComparing, setIsComparing] = useState(false);
  const end = useRef<HTMLDivElement>(null);
  const live = useLive("messages");
  const list = useList(
    userId,
    async (wanted, signal) => {
      const { items, total } = await fetchMessages(userId, wanted, signal);
      const conversation = await readConversation(userId, items);
      return { items: conversation.messages, total, peer: conversation.peer };
    },
    live
  );
  const messages = list.data?.items;
  const newest = messages?.[0]?.id;
  const hasUnread = messages?.some(({ senderId, readAt }) => senderId === userId && !readAt);

  // No event tells that the neighbor set up messages.
  const { reload } = list;
  const minutes = useTicks(list.data !== undefined && !list.data.peer, MINUTE_MS);
  useEffect(() => {
    if (minutes > 0) {
      reload();
    }
  }, [minutes, reload]);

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
      {({ items, peer }) => (
        <div className="flex min-h-0 flex-1 flex-col gap-3">
          <PeerNotice name={name} peer={peer} onCompare={() => setIsComparing(true)} />
          <div className="flex min-h-0 flex-1 flex-col overflow-y-auto">
            {list.showMore && (
              <Button variant="secondary" className="self-center" onClick={list.showMore}>
                Show Earlier Messages
              </Button>
            )}
            {items.length === 0 && peer && accepts && <EmptyState title="No Messages Yet" />}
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
          {accepts && peer && peer.familiarity !== "changed" && (
            <Composer key={userId} userId={userId} name={name} latestGroup={items[0]?.groupId} />
          )}
          {isComparing && peer && (
            <CodeDialog
              userId={userId}
              name={name}
              peer={peer}
              onAccepted={list.reload}
              onClose={() => setIsComparing(false)}
            />
          )}
        </div>
      )}
    </RemoteView>
  );
};

type MessageProps = { message: OpenedMessage; previous?: OpenedMessage; isMine: boolean };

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
