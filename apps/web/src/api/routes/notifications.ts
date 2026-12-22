import {
  detailsResponseSchema,
  listResponseSchema,
  type NotificationResponse,
  notificationResponseSchema,
  type PushSettingsResponse,
  pushSettingsResponseSchema,
  type SubscribePushRequest,
} from "@neighborhood/contracts";
import { apiFetch, apiPages, apiSend, type Page } from "@web/api/client";
import API from "@web/api/endpoints";

const notifications = listResponseSchema(notificationResponseSchema);
const push = detailsResponseSchema(pushSettingsResponseSchema);

export function fetchNotifications(
  unread: boolean,
  wanted: number,
  signal?: AbortSignal
): Promise<Page<NotificationResponse>> {
  return apiPages(`${API.notifications}?unread=${unread}`, notifications, wanted, signal);
}

/** Without `ids`, all of them. */
export function readNotifications(ids?: string[]): Promise<void> {
  return apiSend(API.readNotifications, { method: "POST", body: { ids } });
}

export async function fetchPushSettings(): Promise<PushSettingsResponse> {
  return (await apiFetch(API.push, push)).data;
}

export function subscribePush(body: SubscribePushRequest): Promise<void> {
  return apiSend(API.push, { method: "PUT", body });
}

export function unsubscribePush(endpoint: string): Promise<void> {
  return apiSend(API.unsubscribePush, { method: "POST", body: { endpoint } });
}
