import {
  type BillResponse,
  billResponseSchema,
  detailsResponseSchema,
  type IssueBillsResponse,
  issueBillsResponseSchema,
  listResponseSchema,
  type RateResponse,
  rateResponseSchema,
  type SetRateRequest,
} from "@neighborhood/contracts";
import { apiFetch, apiPages, type Page } from "@web/api/client";
import API from "@web/api/endpoints";

const rates = listResponseSchema(rateResponseSchema);
const rate = detailsResponseSchema(rateResponseSchema);
const bills = listResponseSchema(billResponseSchema);
const bill = detailsResponseSchema(billResponseSchema);
const issued = detailsResponseSchema(issueBillsResponseSchema);

type BillsFilter = { householdId?: string; month?: string };

/** The latest first. */
export async function fetchRates(): Promise<RateResponse[]> {
  return (await apiFetch(API.rates, rates)).items;
}

export async function setRate(month: string, body: SetRateRequest): Promise<void> {
  await apiFetch(API.rate(month), rate, { method: "PUT", body });
}

export function fetchBills(
  { householdId, month }: BillsFilter,
  wanted: number,
  signal?: AbortSignal
): Promise<Page<BillResponse>> {
  const query = new URLSearchParams();
  if (householdId) {
    query.set("householdId", householdId);
  }
  if (month) {
    query.set("month", month);
  }
  return apiPages(`${API.bills}?${query}`, bills, wanted, signal);
}

export async function fetchBill(id: string): Promise<BillResponse> {
  return (await apiFetch(API.bill(id), bill)).data;
}

export async function issueBills(month: string): Promise<IssueBillsResponse> {
  return (await apiFetch(API.issueBills, issued, { method: "POST", body: { month } })).data;
}

export async function voidBill(id: string, reason: string): Promise<void> {
  await apiFetch(API.voidBill(id), bill, { method: "POST", body: { reason } });
}
