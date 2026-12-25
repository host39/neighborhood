import {
  authRoutes,
  type SharingGroupResponse,
  type SharingPublicKey,
  type SharingResponse,
  sharingBodySchema,
  sharingGroupBodySchema,
  sharingPersonBodySchema,
  type VaultResponse,
  vaultBodySchema,
  vaultNextBodySchema,
} from "@rsauth/contracts";
import { ApiError, apiFetch, apiSend } from "@web/api/client";
import API from "@web/api/endpoints";

/** What a route answers, or `undefined` for a `404`. */
async function found<T>(
  path: string,
  schema: { parse: (body: unknown) => { data: T } }
): Promise<T | undefined> {
  try {
    return (await apiFetch(API.accounts(path), schema, { expects: 404 })).data;
  } catch (error) {
    if (error instanceof ApiError && error.status === 404) {
      return undefined;
    }
    throw error;
  }
}

/** The sealed key of the account. `undefined` before messages are set up. */
export function fetchVault(): Promise<VaultResponse | undefined> {
  return found(authRoutes.vault, vaultBodySchema);
}

export async function fetchNextEpoch(): Promise<number> {
  return (await apiFetch(API.accounts(authRoutes.vaultNext), vaultNextBodySchema)).data.epoch;
}

/** `token` is of a session that started a moment ago. */
export function createVault(body: unknown, token: string): Promise<void> {
  return apiSend(API.accounts(authRoutes.vault), { method: "POST", body, token });
}

export function changeVault(body: unknown): Promise<void> {
  return apiSend(API.accounts(authRoutes.vault), { method: "PATCH", body });
}

/** The account's sealed sharing key and the neighbors' keys it accepted. */
export function fetchSharing(): Promise<SharingResponse | undefined> {
  return found(authRoutes.sharing, sharingBodySchema);
}

export async function saveSharing(body: unknown): Promise<number> {
  const options = { method: "PUT", body } as const;
  return (await apiFetch(API.accounts(authRoutes.sharing), sharingBodySchema, options)).data
    .revision;
}

/** A neighbor's public key. `undefined` when they have not set messages up. */
export function fetchPersonKey(userId: string): Promise<SharingPublicKey | undefined> {
  return found(authRoutes.sharingPerson(userId), sharingPersonBodySchema);
}

export async function fetchGroup(id: string, from?: number): Promise<SharingGroupResponse> {
  const query = from === undefined ? "" : `?from=${from}`;
  const path = `${API.accounts(authRoutes.sharingGroup(id))}${query}`;
  return (await apiFetch(path, sharingGroupBodySchema)).data;
}

/** Joins a group that a neighbor made. Does nothing for a member. */
export function acceptGroup(id: string): Promise<void> {
  return apiSend(API.accounts(authRoutes.acceptSharingGroup(id)), { method: "POST" });
}

export function createGroup(body: unknown): Promise<void> {
  return apiSend(API.accounts(authRoutes.sharingGroups), { method: "POST", body });
}
