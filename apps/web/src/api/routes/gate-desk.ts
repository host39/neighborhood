import {
  detailsResponseSchema,
  type GateResponse,
  type GateRules,
  gateResponseSchema,
  gateRulesSchema,
  listResponseSchema,
  type UpdateGateRequest,
  type WatchEntryResponse,
  type WatchRequest,
  watchEntryResponseSchema,
} from "@neighborhood/contracts";
import { apiFetch, apiSend } from "@web/api/client";
import API from "@web/api/endpoints";

const gates = listResponseSchema(gateResponseSchema);
const gate = detailsResponseSchema(gateResponseSchema);
const rules = detailsResponseSchema(gateRulesSchema);
const entries = listResponseSchema(watchEntryResponseSchema);
const entry = detailsResponseSchema(watchEntryResponseSchema);

/** Closed gates too, because the log still names them. */
export async function fetchGates(signal?: AbortSignal): Promise<GateResponse[]> {
  return (await apiFetch(API.gates, gates, { signal })).items;
}

export async function createGate(name: string): Promise<void> {
  await apiFetch(API.gates, gate, { method: "POST", body: { name } });
}

export async function updateGate(id: string, body: UpdateGateRequest): Promise<void> {
  await apiFetch(API.gate(id), gate, { method: "PATCH", body });
}

export async function fetchGateRules(signal?: AbortSignal): Promise<GateRules> {
  return (await apiFetch(API.gateRules, rules, { signal })).data;
}

export async function setGateRules(body: GateRules): Promise<void> {
  await apiFetch(API.gateRules, rules, { method: "PUT", body });
}

export async function fetchWatchList(signal?: AbortSignal): Promise<WatchEntryResponse[]> {
  return (await apiFetch(API.watchList, entries, { signal })).items;
}

export async function addToWatchList(body: WatchRequest): Promise<void> {
  await apiFetch(API.watchList, entry, { method: "POST", body });
}

export function removeFromWatchList(id: string): Promise<void> {
  return apiSend(API.watchEntry(id), { method: "DELETE" });
}
