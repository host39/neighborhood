import type { NotificationKind, NotificationResponse } from "@neighborhood/contracts";
import { fetchNotifications, readNotifications } from "@web/api/routes/notifications";
import Button from "@web/components/Button/Button";
import { Page } from "@web/components/Layout/Page";
import { PageHeader } from "@web/components/Layout/PageHeader";
import { PageTitle } from "@web/components/Layout/PageTitle";
import { ListView } from "@web/components/Lists/ListView";
import { Pill } from "@web/components/Lists/Pill";
import { Row } from "@web/components/Lists/Row";
import { formatMoment } from "@web/format";
import { useAction } from "@web/hooks/useAction";
import { useList } from "@web/hooks/useList";
import { touch, useLive } from "@web/live/events";
import { log } from "@web/logging";
import path from "@web/routes/path";
import type { FC } from "react";
import { generatePath } from "react-router-dom";

const KINDS: Record<NotificationKind, { title: string; to: string }> = {
  announcement: { title: "New Announcement", to: path.posts },
  post: { title: "New Post From a Neighbor You Follow", to: path.posts },
  visitor_request: { title: "Somebody Was at the Gate", to: path.visitor },
  ticket: { title: "News About a Ticket", to: path.ticket },
  bill: { title: "New Bill", to: path.bill },
  bill_reminder: { title: "A Bill Is Not Paid Yet", to: path.bill },
  reservation_cancelled: { title: "A Booking Was Cancelled", to: path.amenities },
};

function markRead({ id, readAt }: NotificationResponse): void {
  if (!readAt) {
    readNotifications([id]).then(
      () => touch("notifications"),
      (reason: unknown) => log("warn", "web.notifications.read.failed", { reason: String(reason) })
    );
  }
}

const NotificationsPage: FC = () => {
  const { isRunning, run } = useAction();
  const list = useList(
    "notifications",
    (wanted, signal) => fetchNotifications(false, wanted, signal),
    useLive("notifications")
  );
  const hasUnread = list.data?.items.some(({ readAt }) => !readAt);
  return (
    <Page>
      <PageTitle page="Notifications" />
      <PageHeader
        title="Notifications"
        actions={
          hasUnread && (
            <Button
              variant="secondary"
              disabled={isRunning}
              onClick={async () => {
                await run(() => readNotifications());
                touch("notifications");
              }}
            >
              Mark All as Read
            </Button>
          )
        }
      />
      <ListView list={list} empty="Nothing New">
        {(notification) => {
          const { title, to } = KINDS[notification.kind];
          return (
            <Row
              key={notification.id}
              to={generatePath(to, { id: notification.subjectId })}
              title={title}
              detail={formatMoment(notification.createdAt)}
              end={!notification.readAt && <Pill tone="good">New</Pill>}
              onOpen={() => markRead(notification)}
            />
          );
        }}
      </ListView>
    </Page>
  );
};

export default NotificationsPage;
