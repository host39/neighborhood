import {
  type ContactSettingsResponse,
  type ConversationResponse,
  type CreatePostRequest,
  contactSettingsResponseSchema,
  conversationResponseSchema,
  detailsResponseSchema,
  listResponseSchema,
  type MessageResponse,
  messageResponseSchema,
  type NeighborResponse,
  neighborResponseSchema,
  type PostResponse,
  postResponseSchema,
  type SendMessageRequest,
  type UpdateContactSettingsRequest,
} from "@neighborhood/contracts";
import { apiFetch, apiPages, apiSend, type Page } from "@web/api/client";
import API from "@web/api/endpoints";

const settings = detailsResponseSchema(contactSettingsResponseSchema);
const neighbors = listResponseSchema(neighborResponseSchema);
const conversations = listResponseSchema(conversationResponseSchema);
const messages = listResponseSchema(messageResponseSchema);
const message = detailsResponseSchema(messageResponseSchema);
const posts = listResponseSchema(postResponseSchema);
const post = detailsResponseSchema(postResponseSchema);

export async function fetchSettings(): Promise<ContactSettingsResponse> {
  return (await apiFetch(API.settings, settings)).data;
}

export async function updateSettings(
  body: UpdateContactSettingsRequest
): Promise<ContactSettingsResponse> {
  return (await apiFetch(API.settings, settings, { method: "PATCH", body })).data;
}

export function fetchNeighbors(
  search: string,
  wanted: number,
  signal?: AbortSignal
): Promise<Page<NeighborResponse>> {
  const query = new URLSearchParams(search ? { q: search } : {});
  return apiPages(`${API.directory}?${query}`, neighbors, wanted, signal);
}

export function setBlocked(userId: string, blocked: boolean): Promise<void> {
  return apiSend(API.block(userId), { method: blocked ? "PUT" : "DELETE" });
}

export function setFollowed(userId: string, followed: boolean): Promise<void> {
  return apiSend(API.follow(userId), { method: followed ? "PUT" : "DELETE" });
}

export function fetchConversations(
  wanted: number,
  signal?: AbortSignal
): Promise<Page<ConversationResponse>> {
  return apiPages(API.conversations, conversations, wanted, signal);
}

/** The newest first. */
export function fetchMessages(
  userId: string,
  wanted: number,
  signal?: AbortSignal
): Promise<Page<MessageResponse>> {
  return apiPages(API.conversation(userId), messages, wanted, signal);
}

export async function sendMessage(userId: string, body: SendMessageRequest): Promise<void> {
  await apiFetch(API.conversation(userId), message, { method: "POST", body });
}

export function readMessages(userId: string): Promise<void> {
  return apiSend(API.readConversation(userId), { method: "POST" });
}

export function fetchPosts(wanted: number, signal?: AbortSignal): Promise<Page<PostResponse>> {
  return apiPages(API.posts, posts, wanted, signal);
}

export async function createPost(body: CreatePostRequest): Promise<void> {
  await apiFetch(API.posts, post, { method: "POST", body });
}

export function deletePost(id: string): Promise<void> {
  return apiSend(API.post(id), { method: "DELETE" });
}
