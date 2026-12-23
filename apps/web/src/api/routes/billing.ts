import {
  type BillingSummaryResponse,
  type BillingTerms,
  type BillResponse,
  type BillStanding,
  type BillsPreviewResponse,
  billingSummaryResponseSchema,
  billingTermsSchema,
  billResponseSchema,
  billsPreviewResponseSchema,
  detailsResponseSchema,
  type ExtraChargeRequest,
  type ExtraChargeResponse,
  extraChargeResponseSchema,
  type IssueBillsRequest,
  type IssueBillsResponse,
  issueBillsResponseSchema,
  listResponseSchema,
  type RateResponse,
  type RecordPaymentRequest,
  rateResponseSchema,
  type SetRateRequest,
} from "@neighborhood/contracts";
import { apiFetch, apiPages, apiSend, type Page } from "@web/api/client";
import API from "@web/api/endpoints";

const rates = listResponseSchema(rateResponseSchema);
const rate = detailsResponseSchema(rateResponseSchema);
const bills = listResponseSchema(billResponseSchema);
const bill = detailsResponseSchema(billResponseSchema);
const issued = detailsResponseSchema(issueBillsResponseSchema);

const preview = detailsResponseSchema(billsPreviewResponseSchema);
const terms = detailsResponseSchema(billingTermsSchema);
const charges = listResponseSchema(extraChargeResponseSchema);
const charge = detailsResponseSchema(extraChargeResponseSchema);
const summary = detailsResponseSchema(billingSummaryResponseSchema.nullable());

type BillsFilter = { householdId?: string; month?: string; standing?: BillStanding };

/** The latest first. */
export async function fetchRates(): Promise<RateResponse[]> {
  return (await apiFetch(API.rates, rates)).items;
}

export async function setRate(month: string, body: SetRateRequest): Promise<void> {
  await apiFetch(API.rate(month), rate, { method: "PUT", body });
}

export function fetchBills(
  { householdId, month, standing }: BillsFilter,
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
  if (standing) {
    query.set("standing", standing);
  }
  return apiPages(`${API.bills}?${query}`, bills, wanted, signal);
}

export async function fetchBill(id: string): Promise<BillResponse> {
  return (await apiFetch(API.bill(id), bill)).data;
}

export async function issueBills(body: IssueBillsRequest): Promise<IssueBillsResponse> {
  return (await apiFetch(API.issueBills, issued, { method: "POST", body })).data;
}

export async function voidBill(id: string, reason: string): Promise<void> {
  await apiFetch(API.voidBill(id), bill, { method: "POST", body: { reason } });
}

/** What issuing would do now. Without a day, the terms decide when the bills are due. */
export async function previewBills(
  month: string,
  dueOn: string,
  signal?: AbortSignal
): Promise<BillsPreviewResponse> {
  const query = new URLSearchParams({ month });
  if (dueOn) {
    query.set("dueOn", dueOn);
  }
  return (await apiFetch(`${API.previewBills}?${query}`, preview, { signal })).data;
}

/** Notes down that the household paid. No money moves. */
export async function payBill(id: string, body: RecordPaymentRequest): Promise<void> {
  await apiFetch(API.payment(id), bill, { method: "PUT", body });
}

export async function unpayBill(id: string): Promise<void> {
  await apiFetch(API.payment(id), bill, { method: "DELETE" });
}

export async function remindBill(id: string): Promise<void> {
  await apiFetch(API.remindBill(id), bill, { method: "POST" });
}

export async function fetchTerms(): Promise<BillingTerms> {
  return (await apiFetch(API.billingTerms, terms)).data;
}

export async function setTerms(body: BillingTerms): Promise<void> {
  await apiFetch(API.billingTerms, terms, { method: "PUT", body });
}

export async function fetchCharges(): Promise<ExtraChargeResponse[]> {
  return (await apiFetch(API.charges, charges)).items;
}

/** Changes the charge `id`, or adds one. */
export async function saveCharge(id: string | undefined, body: ExtraChargeRequest): Promise<void> {
  const [path, method] = id ? ([API.charge(id), "PUT"] as const) : ([API.charges, "POST"] as const);
  await apiFetch(path, charge, { method, body });
}

export function deleteCharge(id: string): Promise<void> {
  return apiSend(API.charge(id), { method: "DELETE" });
}

/** Nothing before the first rate. */
export async function fetchBillingSummary(
  signal?: AbortSignal
): Promise<BillingSummaryResponse | undefined> {
  return (await apiFetch(API.billingSummary, summary, { signal })).data ?? undefined;
}
