import {
  type AmenityResponse,
  amenityResponseSchema,
  type CreateAmenityRequest,
  detailsResponseSchema,
  listResponseSchema,
  type ReservationResponse,
  reservationResponseSchema,
  type SlotInput,
  type SlotResponse,
  slotResponseSchema,
  type UpdateAmenityRequest,
} from "@neighborhood/contracts";
import { apiFetch, apiPages, apiSend, type Page } from "@web/api/client";
import API from "@web/api/endpoints";

const amenities = listResponseSchema(amenityResponseSchema);
const amenity = detailsResponseSchema(amenityResponseSchema);
const slots = listResponseSchema(slotResponseSchema);
const reservations = listResponseSchema(reservationResponseSchema);
const reservation = detailsResponseSchema(reservationResponseSchema);

export function fetchAmenities(
  archived: boolean,
  wanted: number,
  signal?: AbortSignal
): Promise<Page<AmenityResponse>> {
  return apiPages(`${API.amenities}?archived=${archived}`, amenities, wanted, signal);
}

export async function createAmenity(body: CreateAmenityRequest): Promise<AmenityResponse> {
  return (await apiFetch(API.amenities, amenity, { method: "POST", body })).data;
}

export async function updateAmenity(id: string, body: UpdateAmenityRequest): Promise<void> {
  await apiFetch(API.amenity(id), amenity, { method: "PATCH", body });
}

export async function fetchSlots(
  id: string,
  from: Date,
  to: Date,
  signal?: AbortSignal
): Promise<SlotResponse[]> {
  const query = new URLSearchParams({ from: from.toISOString(), to: to.toISOString() });
  return (await apiFetch(`${API.amenitySlots(id)}?${query}`, slots, { signal })).items;
}

export async function publishSlots(id: string, body: SlotInput[]): Promise<void> {
  await apiFetch(API.amenitySlots(id), slots, { method: "POST", body: { slots: body } });
}

export function withdrawSlot(id: string): Promise<void> {
  return apiSend(API.slot(id), { method: "DELETE" });
}

export async function reserveSlot(id: string, householdId: string): Promise<ReservationResponse> {
  const options = { method: "POST", body: { householdId } } as const;
  return (await apiFetch(API.reserveSlot(id), reservation, options)).data;
}

export function fetchReservations(
  upcoming: boolean,
  wanted: number,
  signal?: AbortSignal
): Promise<Page<ReservationResponse>> {
  return apiPages(`${API.reservations}?upcoming=${upcoming}`, reservations, wanted, signal);
}

export function cancelReservation(id: string): Promise<void> {
  return apiSend(API.reservation(id), { method: "DELETE" });
}
