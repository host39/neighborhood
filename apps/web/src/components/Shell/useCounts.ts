import { fetchConversations } from "@web/api/routes/community";
import { fetchNotifications } from "@web/api/routes/notifications";
import { useRemote } from "@web/hooks/useRemote";
import { useLive } from "@web/live/events";
import path from "@web/routes/path";
import { useSession } from "@web/session/context";

const CONVERSATIONS = 100;

/** How much is unread, by the address of the page that shows it. */
export function useCounts(): Record<string, number> {
  const { isResident } = useSession();
  const notifications = useRemote(
    "unread",
    (signal) => fetchNotifications(true, 1, signal),
    useLive("notifications")
  );
  const conversations = useRemote(
    isResident ? "conversations" : undefined,
    (signal) => fetchConversations(CONVERSATIONS, signal),
    useLive("messages")
  );
  return {
    [path.notifications]: notifications.data?.total ?? 0,
    [path.directory]: (conversations.data?.items ?? []).reduce(
      (sum, { unread }) => sum + unread,
      0
    ),
  };
}
