import {
  detailsResponseSchema,
  listResponseSchema,
  type OpenTicketRequest,
  type TicketCategory,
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
const details = detailsResponseSchema(ticketDetailsResponseSchema);

type TicketsFilter = {
  /** `unresolved` is every ticket that still needs somebody. */
  status?: TicketStatus | "unresolved";
  category?: TicketCategory;
};

/** The committee sees every ticket, maintenance staff those they have, residents their own. */
export function fetchTickets(
  { status, category }: TicketsFilter,
  wanted: number,
  signal?: AbortSignal
): Promise<Page<TicketResponse>> {
  const query = new URLSearchParams();
  if (status === "unresolved") {
    query.set("unresolved", "true");
  } else if (status) {
    query.set("status", status);
  }
  if (category) {
    query.set("category", category);
  }
  return apiPages(`${API.tickets}?${query}`, tickets, wanted, signal);
}

export async function fetchTicket(id: string): Promise<TicketDetailsResponse> {
  return (await apiFetch(API.ticket(id), details)).data;
}

export async function openTicket(body: OpenTicketRequest): Promise<TicketResponse> {
  return (await apiFetch(API.tickets, details, { method: "POST", body })).data.ticket;
}

export async function updateTicket(id: string, body: UpdateTicketRequest): Promise<void> {
  await apiFetch(API.ticketUpdates(id), details, { method: "POST", body });
}
