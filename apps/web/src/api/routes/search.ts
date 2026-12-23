import {
  type AssistantAnswerResponse,
  type AssistantMessage,
  assistantAnswerResponseSchema,
  detailsResponseSchema,
  type SearchResponse,
  searchResponseSchema,
} from "@neighborhood/contracts";
import { apiFetch } from "@web/api/client";
import API from "@web/api/endpoints";

const found = detailsResponseSchema(searchResponseSchema);
const answer = detailsResponseSchema(assistantAnswerResponseSchema);

export async function search(query: string, signal?: AbortSignal): Promise<SearchResponse> {
  return (await apiFetch(API.search(query), found, { signal })).data;
}

/** The answer to the last of `messages`. The server keeps none of them. */
export async function askAssistant(messages: AssistantMessage[]): Promise<AssistantAnswerResponse> {
  return (await apiFetch(API.assistant, answer, { method: "POST", body: { messages } })).data;
}
