import {
  type Duty,
  listResponseSchema,
  type TeamMemberResponse,
  teamMemberResponseSchema,
} from "@neighborhood/contracts";
import { apiFetch, apiSend } from "@web/api/client";
import API from "@web/api/endpoints";

const team = listResponseSchema(teamMemberResponseSchema);

/** Administrators, the committee and maintenance staff. */
export async function fetchTeam(signal?: AbortSignal): Promise<TeamMemberResponse[]> {
  return (await apiFetch(API.team, team, { signal })).items;
}

export function assignDuty(userId: string, duty: Duty): Promise<void> {
  return apiSend(API.duty(userId), { method: "PUT", body: { duty } });
}

export function endDuty(userId: string): Promise<void> {
  return apiSend(API.duty(userId), { method: "DELETE" });
}
