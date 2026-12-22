import {
  type CreatePassRequest,
  type CreateVisitorRequest,
  detailsResponseSchema,
  listResponseSchema,
  type PassCheckResponse,
  type PassResponse,
  passCheckResponseSchema,
  passResponseSchema,
  type VisitorRequestResponse,
  type VisitResponse,
  visitorRequestResponseSchema,
  visitResponseSchema,
} from "@neighborhood/contracts";
import { apiBlob, apiFetch, apiPages, apiSend, type Page } from "@web/api/client";
import API from "@web/api/endpoints";

const passes = listResponseSchema(passResponseSchema);
const pass = detailsResponseSchema(passResponseSchema);
const check = detailsResponseSchema(passCheckResponseSchema);
const requests = listResponseSchema(visitorRequestResponseSchema);
const request = detailsResponseSchema(visitorRequestResponseSchema);
const visits = listResponseSchema(visitResponseSchema);

export function fetchPasses(wanted: number, signal?: AbortSignal): Promise<Page<PassResponse>> {
  return apiPages(API.passes, passes, wanted, signal);
}

export async function createPass(body: CreatePassRequest): Promise<PassResponse> {
  return (await apiFetch(API.passes, pass, { method: "POST", body })).data;
}

export function revokePass(id: string): Promise<void> {
  return apiSend(API.pass(id), { method: "DELETE" });
}

export async function checkPass(code: string): Promise<PassCheckResponse> {
  return (await apiFetch(API.checkPass, check, { method: "POST", body: { code } })).data;
}

/** Records that the visitor came in, unless the pass stopped working in the meantime. */
export async function admitPass(code: string): Promise<PassCheckResponse> {
  return (await apiFetch(API.admitPass, check, { method: "POST", body: { code } })).data;
}

export function fetchRequests(
  pending: boolean,
  wanted: number,
  signal?: AbortSignal
): Promise<Page<VisitorRequestResponse>> {
  return apiPages(`${API.visitorRequests}?pending=${pending}`, requests, wanted, signal);
}

export async function fetchRequest(id: string): Promise<VisitorRequestResponse> {
  return (await apiFetch(API.visitorRequest(id), request)).data;
}

export async function askResident(body: CreateVisitorRequest): Promise<VisitorRequestResponse> {
  return (await apiFetch(API.visitorRequests, request, { method: "POST", body })).data;
}

export function sendPhoto(id: string, photo: Blob): Promise<void> {
  return apiSend(API.visitorPhoto(id), { method: "PUT", body: photo });
}

export function fetchPhoto(id: string): Promise<Blob> {
  return apiBlob(API.visitorPhoto(id));
}

export async function decideRequest(id: string, approved: boolean): Promise<void> {
  await apiFetch(API.decideVisitor(id), request, { method: "POST", body: { approved } });
}

export async function admitRequest(id: string): Promise<void> {
  await apiFetch(API.admitVisitor(id), request, { method: "POST" });
}

export function fetchVisits(wanted: number, signal?: AbortSignal): Promise<Page<VisitResponse>> {
  return apiPages(API.visits, visits, wanted, signal);
}
