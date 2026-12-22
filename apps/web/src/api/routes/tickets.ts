import {
  detailsResponseSchema,
  listResponseSchema,
  type OpenTicketRequest,
  type TicketDetailsResponse,
  type TicketResponse,
  type TicketStatus,
  ticketDetailsResponseSchema,
  ticketResponseSchema,
  type UpdateTicketRequest,
} from "@neighborhood/contracts";
import { apiFetch, apiPages, type Page } from "@web/api/client";
import API from "@web/api/endpoints";

const tickets = listResponseSchema(ticketResponseSchema);
const ticket = detailsResponseSchema(ticketResponseSchema);
const details = detailsResponseSchema(ticketDetailsResponseSchema);

/** Administrators see every ticket, residents their own. */
export function fetchTickets(
  status: TicketStatus | undefined,
  wanted: number,
  signal?: AbortSignal
): Promise<Page<TicketResponse>> {
  const query = status ? `?status=${status}` : "";
  return apiPages(`${API.tickets}${query}`, tickets, wanted, signal);
}

export async function fetchTicket(id: string): Promise<TicketDetailsResponse> {
  return (await apiFetch(API.ticket(id), details)).data;
}

export async function openTicket(body: OpenTicketRequest): Promise<TicketResponse> {
  return (await apiFetch(API.tickets, ticket, { method: "POST", body })).data;
}

export async function updateTicket(id: string, body: UpdateTicketRequest): Promise<void> {
  await apiFetch(API.ticketUpdates(id), details, { method: "POST", body });
}
