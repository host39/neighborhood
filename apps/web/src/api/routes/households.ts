import {
  type CreateHouseholdRequest,
  detailsResponseSchema,
  type HouseholdChoiceResponse,
  type HouseholdDetailsResponse,
  type HouseholdResponse,
  householdChoiceResponseSchema,
  householdDetailsResponseSchema,
  householdResponseSchema,
  listResponseSchema,
  type MeResponse,
  meResponseSchema,
  type SaveMemberRequest,
  type UpdateHouseholdRequest,
} from "@neighborhood/contracts";
import { apiFetch, apiPages, apiSend, type Page } from "@web/api/client";
import API from "@web/api/endpoints";

const households = listResponseSchema(householdResponseSchema);
const household = detailsResponseSchema(householdResponseSchema);
const details = detailsResponseSchema(householdDetailsResponseSchema);
const choices = listResponseSchema(householdChoiceResponseSchema);
const me = detailsResponseSchema(meResponseSchema);

export async function fetchCaller(): Promise<MeResponse> {
  return (await apiFetch(API.me, me)).data;
}

export function fetchHouseholds(
  archived: boolean,
  wanted: number,
  signal?: AbortSignal
): Promise<Page<HouseholdResponse>> {
  return apiPages(`${API.households}?archived=${archived}`, households, wanted, signal);
}

export async function fetchHousehold(id: string): Promise<HouseholdDetailsResponse> {
  return (await apiFetch(API.household(id), details)).data;
}

export async function createHousehold(body: CreateHouseholdRequest): Promise<HouseholdResponse> {
  return (await apiFetch(API.households, household, { method: "POST", body })).data;
}

export async function updateHousehold(id: string, body: UpdateHouseholdRequest): Promise<void> {
  await apiFetch(API.household(id), household, { method: "PATCH", body });
}

/** Adds a member, or changes how one belongs to the household. */
export function saveMember(id: string, userId: string, body: SaveMemberRequest): Promise<void> {
  return apiSend(API.member(id, userId), { method: "PUT", body });
}

export function removeMember(id: string, userId: string): Promise<void> {
  return apiSend(API.member(id, userId), { method: "DELETE" });
}

/** Every home a visitor can ask for. For administrators and the gate. */
export async function fetchChoices(signal?: AbortSignal): Promise<HouseholdChoiceResponse[]> {
  return (await apiPages(API.gateHouseholds, choices, Number.MAX_SAFE_INTEGER, signal)).items;
}
