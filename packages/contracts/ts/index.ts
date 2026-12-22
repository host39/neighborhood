// Zod schemas for the API contracts. The Rust structs in `packages/contracts/src/` are the source
// of truth: `make contracts` regenerates the types in `ts/generated/`, and each schema below must
// satisfy its generated type, so drift fails `pnpm type-check`. Requests have types only: the API
// validates them.

import type { AmenityResponse } from "@contracts/generated/AmenityResponse";
import type { BillResponse } from "@contracts/generated/BillResponse";
import type { ContactSettingsResponse } from "@contracts/generated/ContactSettingsResponse";
import type { ConversationResponse } from "@contracts/generated/ConversationResponse";
import type { ErrorResponse } from "@contracts/generated/ErrorResponse";
import type { GatePassResponse } from "@contracts/generated/GatePassResponse";
import type { HealthResponse } from "@contracts/generated/HealthResponse";
import type { HomeResponse } from "@contracts/generated/HomeResponse";
import type { HouseholdChoiceResponse } from "@contracts/generated/HouseholdChoiceResponse";
import type { HouseholdDetailsResponse } from "@contracts/generated/HouseholdDetailsResponse";
import type { HouseholdResponse } from "@contracts/generated/HouseholdResponse";
import type { IssueBillsResponse } from "@contracts/generated/IssueBillsResponse";
import type { LiveEvent } from "@contracts/generated/LiveEvent";
import type { MemberResponse } from "@contracts/generated/MemberResponse";
import type { MeResponse } from "@contracts/generated/MeResponse";
import type { MessageResponse } from "@contracts/generated/MessageResponse";
import type { NeighborResponse } from "@contracts/generated/NeighborResponse";
import type { NotificationKind } from "@contracts/generated/NotificationKind";
import type { NotificationResponse } from "@contracts/generated/NotificationResponse";
import type { PassCheckResponse } from "@contracts/generated/PassCheckResponse";
import type { PassRefusal } from "@contracts/generated/PassRefusal";
import type { PassResponse } from "@contracts/generated/PassResponse";
import type { PostResponse } from "@contracts/generated/PostResponse";
import type { PushSettingsResponse } from "@contracts/generated/PushSettingsResponse";
import type { RateResponse } from "@contracts/generated/RateResponse";
import type { ReadyResponse } from "@contracts/generated/ReadyResponse";
import type { ReservationResponse } from "@contracts/generated/ReservationResponse";
import type { Role } from "@contracts/generated/Role";
import type { RootResponse } from "@contracts/generated/RootResponse";
import type { SlotResponse } from "@contracts/generated/SlotResponse";
import type { TicketDetailsResponse } from "@contracts/generated/TicketDetailsResponse";
import type { TicketResponse } from "@contracts/generated/TicketResponse";
import type { TicketStatus } from "@contracts/generated/TicketStatus";
import type { TicketUpdateResponse } from "@contracts/generated/TicketUpdateResponse";
import type { VisitorKind } from "@contracts/generated/VisitorKind";
import type { VisitorRequestResponse } from "@contracts/generated/VisitorRequestResponse";
import type { VisitorRequestStatus } from "@contracts/generated/VisitorRequestStatus";
import type { VisitResponse } from "@contracts/generated/VisitResponse";
import type { Weekday } from "@contracts/generated/Weekday";
import type { WeeklyHours } from "@contracts/generated/WeeklyHours";
import { z } from "zod";

export type { AmenityResponse } from "@contracts/generated/AmenityResponse";
export type { BillResponse } from "@contracts/generated/BillResponse";
export type { ContactSettingsResponse } from "@contracts/generated/ContactSettingsResponse";
export type { ConversationResponse } from "@contracts/generated/ConversationResponse";
export type { CreateAmenityRequest } from "@contracts/generated/CreateAmenityRequest";
export type { CreateHouseholdRequest } from "@contracts/generated/CreateHouseholdRequest";
export type { CreatePassRequest } from "@contracts/generated/CreatePassRequest";
export type { CreatePostRequest } from "@contracts/generated/CreatePostRequest";
export type { CreateVisitorRequest } from "@contracts/generated/CreateVisitorRequest";
export type { DecideVisitorRequest } from "@contracts/generated/DecideVisitorRequest";
export type { DetailsResponse } from "@contracts/generated/DetailsResponse";
export type { ErrorResponse } from "@contracts/generated/ErrorResponse";
export type { GatePassResponse } from "@contracts/generated/GatePassResponse";
export type { HealthResponse } from "@contracts/generated/HealthResponse";
export type { HomeResponse } from "@contracts/generated/HomeResponse";
export type { HouseholdChoiceResponse } from "@contracts/generated/HouseholdChoiceResponse";
export type { HouseholdDetailsResponse } from "@contracts/generated/HouseholdDetailsResponse";
export type { HouseholdResponse } from "@contracts/generated/HouseholdResponse";
export type { IssueBillsRequest } from "@contracts/generated/IssueBillsRequest";
export type { IssueBillsResponse } from "@contracts/generated/IssueBillsResponse";
export type { ListResponse } from "@contracts/generated/ListResponse";
export type { LiveEvent } from "@contracts/generated/LiveEvent";
export type { MemberResponse } from "@contracts/generated/MemberResponse";
export type { MeResponse } from "@contracts/generated/MeResponse";
export type { MessageResponse } from "@contracts/generated/MessageResponse";
export type { NeighborResponse } from "@contracts/generated/NeighborResponse";
export type { NotificationKind } from "@contracts/generated/NotificationKind";
export type { NotificationResponse } from "@contracts/generated/NotificationResponse";
export type { OpenTicketRequest } from "@contracts/generated/OpenTicketRequest";
export type { PassCheckResponse } from "@contracts/generated/PassCheckResponse";
export type { PassCodeRequest } from "@contracts/generated/PassCodeRequest";
export type { PassRefusal } from "@contracts/generated/PassRefusal";
export type { PassResponse } from "@contracts/generated/PassResponse";
export type { PostResponse } from "@contracts/generated/PostResponse";
export type { PublishSlotsRequest } from "@contracts/generated/PublishSlotsRequest";
export type { PushSettingsResponse } from "@contracts/generated/PushSettingsResponse";
export type { RateResponse } from "@contracts/generated/RateResponse";
export type { ReadNotificationsRequest } from "@contracts/generated/ReadNotificationsRequest";
export type { ReadyResponse } from "@contracts/generated/ReadyResponse";
export type { ReservationResponse } from "@contracts/generated/ReservationResponse";
export type { ReserveSlotRequest } from "@contracts/generated/ReserveSlotRequest";
export type { Role } from "@contracts/generated/Role";
export type { RootResponse } from "@contracts/generated/RootResponse";
export type { SendMessageRequest } from "@contracts/generated/SendMessageRequest";
export type { SetRateRequest } from "@contracts/generated/SetRateRequest";
export type { SlotInput } from "@contracts/generated/SlotInput";
export type { SlotResponse } from "@contracts/generated/SlotResponse";
export type { SubscribePushRequest } from "@contracts/generated/SubscribePushRequest";
export type { TicketDetailsResponse } from "@contracts/generated/TicketDetailsResponse";
export type { TicketResponse } from "@contracts/generated/TicketResponse";
export type { TicketStatus } from "@contracts/generated/TicketStatus";
export type { TicketUpdateResponse } from "@contracts/generated/TicketUpdateResponse";
export type { UnsubscribePushRequest } from "@contracts/generated/UnsubscribePushRequest";
export type { UpdateAmenityRequest } from "@contracts/generated/UpdateAmenityRequest";
export type { UpdateContactSettingsRequest } from "@contracts/generated/UpdateContactSettingsRequest";
export type { UpdateHouseholdRequest } from "@contracts/generated/UpdateHouseholdRequest";
export type { UpdateTicketRequest } from "@contracts/generated/UpdateTicketRequest";
export type { VisitorKind } from "@contracts/generated/VisitorKind";
export type { VisitorRequestResponse } from "@contracts/generated/VisitorRequestResponse";
export type { VisitorRequestStatus } from "@contracts/generated/VisitorRequestStatus";
export type { VisitResponse } from "@contracts/generated/VisitResponse";
export type { VoidBillRequest } from "@contracts/generated/VoidBillRequest";
export type { Weekday } from "@contracts/generated/Weekday";
export type { WeeklyHours } from "@contracts/generated/WeeklyHours";

export const REQUEST_ID_HEADER = "X-Request-Id";

/** A moment in UTC, for example `2026-12-21T04:00:00Z`. */
const timestamp = z.iso.datetime();

export const rootResponseSchema = z.object({
  status: z.string(),
}) satisfies z.ZodType<RootResponse>;

export const healthResponseSchema = z.object({
  status: z.string(),
}) satisfies z.ZodType<HealthResponse>;

export const readyResponseSchema = z.object({
  status: z.string(),
  database: z.string(),
}) satisfies z.ZodType<ReadyResponse>;

export const errorResponseSchema = z.object({
  error: z.string(),
  code: z.string().optional(),
  field: z.string().optional(),
  details: z.record(z.string(), z.json()).optional(),
  requestId: z.string().optional(),
}) satisfies z.ZodType<ErrorResponse>;

/** `{ items, total }` list envelope around `item`. */
export function listResponseSchema<T extends z.ZodType>(item: T) {
  return z.object({
    items: z.array(item),
    total: z.number().int().nonnegative(),
  });
}

/** `{ data }` details envelope around `data`. Pass `schema.nullable()` when absence is valid. */
export function detailsResponseSchema<T extends z.ZodType>(data: T) {
  return z.object({ data });
}

export const roleSchema = z.enum(["administrator", "gate", "resident"]) satisfies z.ZodType<Role>;

export const ticketStatusSchema = z.enum([
  "open",
  "in_progress",
  "resolved",
  "closed",
]) satisfies z.ZodType<TicketStatus>;

export const visitorKindSchema = z.enum([
  "guest",
  "delivery",
  "cab",
  "help",
]) satisfies z.ZodType<VisitorKind>;

export const weekdaySchema = z.enum([
  "monday",
  "tuesday",
  "wednesday",
  "thursday",
  "friday",
  "saturday",
  "sunday",
]) satisfies z.ZodType<Weekday>;

export const passRefusalSchema = z.enum([
  "unknown",
  "revoked",
  "too_early",
  "expired",
  "outside_hours",
  "used",
]) satisfies z.ZodType<PassRefusal>;

export const visitorRequestStatusSchema = z.enum([
  "pending",
  "approved",
  "denied",
  "expired",
  "admitted",
]) satisfies z.ZodType<VisitorRequestStatus>;

export const notificationKindSchema = z.enum([
  "announcement",
  "post",
  "visitor_request",
  "ticket",
  "bill",
  "reservation_cancelled",
]) satisfies z.ZodType<NotificationKind>;

export const homeResponseSchema = z.object({
  id: z.uuid(),
  label: z.string(),
  area: z.number().int().nonnegative(),
  since: timestamp,
}) satisfies z.ZodType<HomeResponse>;

export const meResponseSchema = z.object({
  userId: z.uuid(),
  role: roleSchema,
  households: z.array(homeResponseSchema),
}) satisfies z.ZodType<MeResponse>;

export const householdResponseSchema = z.object({
  id: z.uuid(),
  label: z.string(),
  area: z.number().int().nonnegative(),
  createdAt: timestamp,
  archivedAt: timestamp.nullable(),
}) satisfies z.ZodType<HouseholdResponse>;

export const memberResponseSchema = z.object({
  userId: z.uuid(),
  name: z.string().nullable(),
  since: timestamp,
}) satisfies z.ZodType<MemberResponse>;

export const householdDetailsResponseSchema = z.object({
  household: householdResponseSchema,
  members: z.array(memberResponseSchema),
}) satisfies z.ZodType<HouseholdDetailsResponse>;

export const householdChoiceResponseSchema = z.object({
  id: z.uuid(),
  label: z.string(),
}) satisfies z.ZodType<HouseholdChoiceResponse>;

export const rateResponseSchema = z.object({
  month: z.string(),
  price: z.number().int().nonnegative(),
  currency: z.string(),
}) satisfies z.ZodType<RateResponse>;

export const billResponseSchema = z.object({
  id: z.uuid(),
  householdId: z.uuid(),
  householdLabel: z.string(),
  month: z.string(),
  area: z.number().int().nonnegative(),
  price: z.number().int().nonnegative(),
  currency: z.string(),
  amount: z.number().int().nonnegative(),
  issuedAt: timestamp,
  voidedAt: timestamp.nullable(),
  voidReason: z.string().nullable(),
}) satisfies z.ZodType<BillResponse>;

export const issueBillsResponseSchema = z.object({
  issued: z.number().int().nonnegative(),
  amount: z.number().int().nonnegative(),
}) satisfies z.ZodType<IssueBillsResponse>;

export const amenityResponseSchema = z.object({
  id: z.uuid(),
  name: z.string(),
  description: z.string().nullable(),
  createdAt: timestamp,
  archivedAt: timestamp.nullable(),
}) satisfies z.ZodType<AmenityResponse>;

export const slotResponseSchema = z.object({
  id: z.uuid(),
  amenityId: z.uuid(),
  startsAt: timestamp,
  endsAt: timestamp,
  capacity: z.number().int().nonnegative(),
  reserved: z.number().int().nonnegative(),
  reservationId: z.uuid().nullable(),
}) satisfies z.ZodType<SlotResponse>;

export const reservationResponseSchema = z.object({
  id: z.uuid(),
  slotId: z.uuid(),
  amenityId: z.uuid(),
  amenityName: z.string(),
  householdId: z.uuid(),
  householdLabel: z.string(),
  startsAt: timestamp,
  endsAt: timestamp,
  createdAt: timestamp,
  cancelledAt: timestamp.nullable(),
}) satisfies z.ZodType<ReservationResponse>;

export const ticketResponseSchema = z.object({
  id: z.uuid(),
  householdId: z.uuid(),
  householdLabel: z.string(),
  authorId: z.uuid(),
  title: z.string(),
  body: z.string(),
  status: ticketStatusSchema,
  createdAt: timestamp,
  updatedAt: timestamp,
}) satisfies z.ZodType<TicketResponse>;

export const ticketUpdateResponseSchema = z.object({
  id: z.uuid(),
  authorId: z.uuid().nullable(),
  administrator: z.boolean(),
  status: ticketStatusSchema.nullable(),
  body: z.string().nullable(),
  createdAt: timestamp,
}) satisfies z.ZodType<TicketUpdateResponse>;

export const ticketDetailsResponseSchema = z.object({
  ticket: ticketResponseSchema,
  updates: z.array(ticketUpdateResponseSchema),
}) satisfies z.ZodType<TicketDetailsResponse>;

export const weeklyHoursSchema = z.object({
  days: z.array(weekdaySchema),
  from: z.string(),
  to: z.string(),
}) satisfies z.ZodType<WeeklyHours>;

export const passResponseSchema = z.object({
  id: z.uuid(),
  householdId: z.uuid(),
  householdLabel: z.string(),
  createdBy: z.uuid().nullable(),
  kind: visitorKindSchema,
  visitorName: z.string(),
  code: z.string(),
  validFrom: timestamp,
  validUntil: timestamp,
  weekly: weeklyHoursSchema.nullable(),
  createdAt: timestamp,
  revokedAt: timestamp.nullable(),
  usedAt: timestamp.nullable(),
}) satisfies z.ZodType<PassResponse>;

export const gatePassResponseSchema = z.object({
  id: z.uuid(),
  householdId: z.uuid(),
  householdLabel: z.string(),
  kind: visitorKindSchema,
  visitorName: z.string(),
  validFrom: timestamp,
  validUntil: timestamp,
  weekly: weeklyHoursSchema.nullable(),
}) satisfies z.ZodType<GatePassResponse>;

export const passCheckResponseSchema = z.object({
  allowed: z.boolean(),
  refusal: passRefusalSchema.nullable(),
  pass: gatePassResponseSchema.nullable(),
}) satisfies z.ZodType<PassCheckResponse>;

export const visitorRequestResponseSchema = z.object({
  id: z.uuid(),
  householdId: z.uuid(),
  householdLabel: z.string(),
  kind: visitorKindSchema,
  visitorName: z.string(),
  note: z.string().nullable(),
  status: visitorRequestStatusSchema,
  hasPhoto: z.boolean(),
  createdAt: timestamp,
  decidedAt: timestamp.nullable(),
  decidedBy: z.uuid().nullable(),
  admittedAt: timestamp.nullable(),
}) satisfies z.ZodType<VisitorRequestResponse>;

export const visitResponseSchema = z.object({
  id: z.uuid(),
  householdId: z.uuid(),
  householdLabel: z.string(),
  passId: z.uuid().nullable(),
  requestId: z.uuid().nullable(),
  admittedBy: z.uuid().nullable(),
  kind: visitorKindSchema,
  visitorName: z.string(),
  enteredAt: timestamp,
}) satisfies z.ZodType<VisitResponse>;

export const contactSettingsResponseSchema = z.object({
  messages: z.boolean(),
  calls: z.boolean(),
  announcements: z.boolean(),
  tickets: z.boolean(),
  phone: z.string().nullable(),
}) satisfies z.ZodType<ContactSettingsResponse>;

export const neighborResponseSchema = z.object({
  userId: z.uuid(),
  name: z.string(),
  households: z.array(z.string()),
  acceptsMessages: z.boolean(),
  phone: z.string().nullable(),
  blocked: z.boolean(),
  followed: z.boolean(),
}) satisfies z.ZodType<NeighborResponse>;

export const messageResponseSchema = z.object({
  id: z.uuid(),
  senderId: z.uuid(),
  recipientId: z.uuid(),
  groupId: z.uuid(),
  kid: z.string(),
  sealed: z.string(),
  createdAt: timestamp,
  readAt: timestamp.nullable(),
}) satisfies z.ZodType<MessageResponse>;

export const conversationResponseSchema = z.object({
  userId: z.uuid(),
  name: z.string().nullable(),
  last: messageResponseSchema,
  unread: z.number().int().nonnegative(),
}) satisfies z.ZodType<ConversationResponse>;

export const postResponseSchema = z.object({
  id: z.uuid(),
  authorId: z.uuid().nullable(),
  authorName: z.string().nullable(),
  announcement: z.boolean(),
  title: z.string(),
  body: z.string(),
  createdAt: timestamp,
}) satisfies z.ZodType<PostResponse>;

export const notificationResponseSchema = z.object({
  id: z.uuid(),
  kind: notificationKindSchema,
  subjectId: z.uuid(),
  createdAt: timestamp,
  readAt: timestamp.nullable(),
}) satisfies z.ZodType<NotificationResponse>;

export const liveEventSchema = z.discriminatedUnion("type", [
  z.object({ type: z.literal("notification"), notification: notificationResponseSchema }),
  z.object({
    type: z.literal("visitor_answer"),
    requestId: z.uuid(),
    status: visitorRequestStatusSchema,
  }),
  z.object({ type: z.literal("message"), userId: z.uuid() }),
]) satisfies z.ZodType<LiveEvent>;

export const pushSettingsResponseSchema = z.object({
  publicKey: z.string().nullable(),
}) satisfies z.ZodType<PushSettingsResponse>;
