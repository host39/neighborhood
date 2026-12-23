// Zod schemas for the API contracts. The Rust structs in `packages/contracts/src/` are the source
// of truth: `make contracts` regenerates the types in `ts/generated/`, and each schema below must
// satisfy its generated type, so drift fails `pnpm type-check`. Requests have types only: the API
// validates them.

import type { AmenityResponse } from "@contracts/generated/AmenityResponse";
import type { AnswerTableResponse } from "@contracts/generated/AnswerTableResponse";
import type { AssistantAnswerResponse } from "@contracts/generated/AssistantAnswerResponse";
import type { BillingSummaryResponse } from "@contracts/generated/BillingSummaryResponse";
import type { BillingTerms } from "@contracts/generated/BillingTerms";
import type { BillLineResponse } from "@contracts/generated/BillLineResponse";
import type { BillResponse } from "@contracts/generated/BillResponse";
import type { BillStatus } from "@contracts/generated/BillStatus";
import type { BillsPreviewResponse } from "@contracts/generated/BillsPreviewResponse";
import type { ChargeBasis } from "@contracts/generated/ChargeBasis";
import type { ContactSettingsResponse } from "@contracts/generated/ContactSettingsResponse";
import type { ConversationResponse } from "@contracts/generated/ConversationResponse";
import type { ErrorResponse } from "@contracts/generated/ErrorResponse";
import type { ExpectedVisitorResponse } from "@contracts/generated/ExpectedVisitorResponse";
import type { ExtraChargeResponse } from "@contracts/generated/ExtraChargeResponse";
import type { GatePassResponse } from "@contracts/generated/GatePassResponse";
import type { GateResponse } from "@contracts/generated/GateResponse";
import type { GateRules } from "@contracts/generated/GateRules";
import type { GateSummaryResponse } from "@contracts/generated/GateSummaryResponse";
import type { HealthResponse } from "@contracts/generated/HealthResponse";
import type { HomeResponse } from "@contracts/generated/HomeResponse";
import type { HomeResultResponse } from "@contracts/generated/HomeResultResponse";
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
import type { PaymentMethod } from "@contracts/generated/PaymentMethod";
import type { PaymentResponse } from "@contracts/generated/PaymentResponse";
import type { PostResponse } from "@contracts/generated/PostResponse";
import type { PushSettingsResponse } from "@contracts/generated/PushSettingsResponse";
import type { RateResponse } from "@contracts/generated/RateResponse";
import type { ReadyResponse } from "@contracts/generated/ReadyResponse";
import type { Relation } from "@contracts/generated/Relation";
import type { ReservationResponse } from "@contracts/generated/ReservationResponse";
import type { Role } from "@contracts/generated/Role";
import type { RootResponse } from "@contracts/generated/RootResponse";
import type { SearchResponse } from "@contracts/generated/SearchResponse";
import type { SlotResponse } from "@contracts/generated/SlotResponse";
import type { TeamMemberResponse } from "@contracts/generated/TeamMemberResponse";
import type { TicketCategory } from "@contracts/generated/TicketCategory";
import type { TicketDetailsResponse } from "@contracts/generated/TicketDetailsResponse";
import type { TicketResponse } from "@contracts/generated/TicketResponse";
import type { TicketStatus } from "@contracts/generated/TicketStatus";
import type { TicketUpdateResponse } from "@contracts/generated/TicketUpdateResponse";
import type { VisitorKind } from "@contracts/generated/VisitorKind";
import type { VisitorRequestResponse } from "@contracts/generated/VisitorRequestResponse";
import type { VisitorRequestStatus } from "@contracts/generated/VisitorRequestStatus";
import type { VisitResponse } from "@contracts/generated/VisitResponse";
import type { WatchEntryResponse } from "@contracts/generated/WatchEntryResponse";
import type { Weekday } from "@contracts/generated/Weekday";
import type { WeeklyHours } from "@contracts/generated/WeeklyHours";
import { z } from "zod";

export type { AdmitPassRequest } from "@contracts/generated/AdmitPassRequest";
export type { AmenityResponse } from "@contracts/generated/AmenityResponse";
export type { AnswerTableResponse } from "@contracts/generated/AnswerTableResponse";
export type { AskAssistantRequest } from "@contracts/generated/AskAssistantRequest";
export type { AssignDutyRequest } from "@contracts/generated/AssignDutyRequest";
export type { AssistantAnswerResponse } from "@contracts/generated/AssistantAnswerResponse";
export type { AssistantMessage } from "@contracts/generated/AssistantMessage";
export type { BillingSummaryResponse } from "@contracts/generated/BillingSummaryResponse";
export type { BillingTerms } from "@contracts/generated/BillingTerms";
export type { BillLineResponse } from "@contracts/generated/BillLineResponse";
export type { BillResponse } from "@contracts/generated/BillResponse";
export type { BillStanding } from "@contracts/generated/BillStanding";
export type { BillStatus } from "@contracts/generated/BillStatus";
export type { BillsPreviewResponse } from "@contracts/generated/BillsPreviewResponse";
export type { ChargeBasis } from "@contracts/generated/ChargeBasis";
export type { ContactSettingsResponse } from "@contracts/generated/ContactSettingsResponse";
export type { ConversationResponse } from "@contracts/generated/ConversationResponse";
export type { CreateAmenityRequest } from "@contracts/generated/CreateAmenityRequest";
export type { CreateGateRequest } from "@contracts/generated/CreateGateRequest";
export type { CreateHouseholdRequest } from "@contracts/generated/CreateHouseholdRequest";
export type { CreatePassRequest } from "@contracts/generated/CreatePassRequest";
export type { CreatePostRequest } from "@contracts/generated/CreatePostRequest";
export type { CreateVisitorRequest } from "@contracts/generated/CreateVisitorRequest";
export type { DecideVisitorRequest } from "@contracts/generated/DecideVisitorRequest";
export type { DetailsResponse } from "@contracts/generated/DetailsResponse";
export type { Duty } from "@contracts/generated/Duty";
export type { ErrorResponse } from "@contracts/generated/ErrorResponse";
export type { ExpectedVisitorResponse } from "@contracts/generated/ExpectedVisitorResponse";
export type { ExtraChargeRequest } from "@contracts/generated/ExtraChargeRequest";
export type { ExtraChargeResponse } from "@contracts/generated/ExtraChargeResponse";
export type { GatePassResponse } from "@contracts/generated/GatePassResponse";
export type { GateResponse } from "@contracts/generated/GateResponse";
export type { GateRules } from "@contracts/generated/GateRules";
export type { GateSummaryResponse } from "@contracts/generated/GateSummaryResponse";
export type { HealthResponse } from "@contracts/generated/HealthResponse";
export type { HomeResponse } from "@contracts/generated/HomeResponse";
export type { HomeResultResponse } from "@contracts/generated/HomeResultResponse";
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
export type { PaymentMethod } from "@contracts/generated/PaymentMethod";
export type { PaymentResponse } from "@contracts/generated/PaymentResponse";
export type { PostResponse } from "@contracts/generated/PostResponse";
export type { PublishSlotsRequest } from "@contracts/generated/PublishSlotsRequest";
export type { PushSettingsResponse } from "@contracts/generated/PushSettingsResponse";
export type { RateResponse } from "@contracts/generated/RateResponse";
export type { ReadNotificationsRequest } from "@contracts/generated/ReadNotificationsRequest";
export type { ReadyResponse } from "@contracts/generated/ReadyResponse";
export type { RecordPaymentRequest } from "@contracts/generated/RecordPaymentRequest";
export type { Relation } from "@contracts/generated/Relation";
export type { ReservationResponse } from "@contracts/generated/ReservationResponse";
export type { ReserveSlotRequest } from "@contracts/generated/ReserveSlotRequest";
export type { Role } from "@contracts/generated/Role";
export type { RootResponse } from "@contracts/generated/RootResponse";
export type { SaveMemberRequest } from "@contracts/generated/SaveMemberRequest";
export type { SearchResponse } from "@contracts/generated/SearchResponse";
export type { SendMessageRequest } from "@contracts/generated/SendMessageRequest";
export type { SetRateRequest } from "@contracts/generated/SetRateRequest";
export type { SlotInput } from "@contracts/generated/SlotInput";
export type { SlotResponse } from "@contracts/generated/SlotResponse";
export type { Speaker } from "@contracts/generated/Speaker";
export type { SubscribePushRequest } from "@contracts/generated/SubscribePushRequest";
export type { TeamMemberResponse } from "@contracts/generated/TeamMemberResponse";
export type { TicketCategory } from "@contracts/generated/TicketCategory";
export type { TicketDetailsResponse } from "@contracts/generated/TicketDetailsResponse";
export type { TicketResponse } from "@contracts/generated/TicketResponse";
export type { TicketStatus } from "@contracts/generated/TicketStatus";
export type { TicketUpdateResponse } from "@contracts/generated/TicketUpdateResponse";
export type { UnsubscribePushRequest } from "@contracts/generated/UnsubscribePushRequest";
export type { UpdateAmenityRequest } from "@contracts/generated/UpdateAmenityRequest";
export type { UpdateContactSettingsRequest } from "@contracts/generated/UpdateContactSettingsRequest";
export type { UpdateGateRequest } from "@contracts/generated/UpdateGateRequest";
export type { UpdateHouseholdRequest } from "@contracts/generated/UpdateHouseholdRequest";
export type { UpdateTicketRequest } from "@contracts/generated/UpdateTicketRequest";
export type { VisitorAnswer } from "@contracts/generated/VisitorAnswer";
export type { VisitorKind } from "@contracts/generated/VisitorKind";
export type { VisitorRequestResponse } from "@contracts/generated/VisitorRequestResponse";
export type { VisitorRequestStatus } from "@contracts/generated/VisitorRequestStatus";
export type { VisitResponse } from "@contracts/generated/VisitResponse";
export type { VoidBillRequest } from "@contracts/generated/VoidBillRequest";
export type { WatchEntryResponse } from "@contracts/generated/WatchEntryResponse";
export type { WatchRequest } from "@contracts/generated/WatchRequest";
export type { Weekday } from "@contracts/generated/Weekday";
export type { WeeklyHours } from "@contracts/generated/WeeklyHours";

export const REQUEST_ID_HEADER = "X-Request-Id";

/** A moment in UTC, for example `2026-12-21T04:00:00Z`. */
const timestamp = z.iso.datetime();

/** A day in the community, for example `2026-12-21`. */
const day = z.iso.date();

/** Money in the smallest unit of its currency. */
const minorUnits = z.number().int().nonnegative();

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

export const roleSchema = z.enum([
  "administrator",
  "gate",
  "resident",
  "committee",
  "maintenance",
]) satisfies z.ZodType<Role>;

export const ticketStatusSchema = z.enum([
  "open",
  "in_progress",
  "waiting",
  "resolved",
  "closed",
]) satisfies z.ZodType<TicketStatus>;

export const ticketCategorySchema = z.enum([
  "plumbing",
  "electrical",
  "lifts",
  "amenities",
  "cleaning",
  "security",
  "other",
]) satisfies z.ZodType<TicketCategory>;

export const billStatusSchema = z.enum([
  "due",
  "overdue",
  "paid",
  "void",
]) satisfies z.ZodType<BillStatus>;

export const paymentMethodSchema = z.enum([
  "upi",
  "bank",
  "cash",
  "cheque",
  "other",
]) satisfies z.ZodType<PaymentMethod>;

export const chargeBasisSchema = z.enum(["home", "area"]) satisfies z.ZodType<ChargeBasis>;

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
  "left_at_gate",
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
  "bill_reminder",
  "reservation_cancelled",
]) satisfies z.ZodType<NotificationKind>;

export const relationSchema = z.enum(["owner", "tenant", "family"]) satisfies z.ZodType<Relation>;

export const homeResponseSchema = z.object({
  id: z.uuid(),
  label: z.string(),
  area: z.number().int().nonnegative(),
  relation: relationSchema,
  absent: z.boolean(),
  since: timestamp,
}) satisfies z.ZodType<HomeResponse>;

export const meResponseSchema = z.object({
  userId: z.uuid(),
  role: roleSchema,
  households: z.array(homeResponseSchema),
  assistant: z.boolean(),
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
  relation: relationSchema,
  absent: z.boolean(),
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

export const billLineResponseSchema = z.object({
  name: z.string(),
  amount: minorUnits,
}) satisfies z.ZodType<BillLineResponse>;

export const paymentResponseSchema = z.object({
  paidOn: day,
  method: paymentMethodSchema,
  lateFee: minorUnits,
  recordedAt: timestamp,
}) satisfies z.ZodType<PaymentResponse>;

export const billResponseSchema = z.object({
  id: z.uuid(),
  householdId: z.uuid(),
  householdLabel: z.string(),
  month: z.string(),
  area: z.number().int().nonnegative(),
  price: z.number().int().nonnegative(),
  currency: z.string(),
  charges: z.array(billLineResponseSchema),
  amount: minorUnits,
  dueOn: day,
  lateFee: minorUnits,
  status: billStatusSchema,
  owed: minorUnits,
  issuedAt: timestamp,
  remindedAt: timestamp.nullable(),
  payment: paymentResponseSchema.nullable(),
  voidedAt: timestamp.nullable(),
  voidReason: z.string().nullable(),
}) satisfies z.ZodType<BillResponse>;

export const issueBillsResponseSchema = z.object({
  issued: z.number().int().nonnegative(),
  amount: z.number().int().nonnegative(),
}) satisfies z.ZodType<IssueBillsResponse>;

export const billsPreviewResponseSchema = z.object({
  homes: z.number().int().nonnegative(),
  amount: minorUnits,
  smallest: minorUnits,
  largest: minorUnits,
  currency: z.string(),
  dueOn: day,
}) satisfies z.ZodType<BillsPreviewResponse>;

export const billingTermsSchema = z.object({
  dueDay: z.number().int().nonnegative(),
  lateFee: minorUnits,
  reminderDays: z.number().int().nonnegative(),
}) satisfies z.ZodType<BillingTerms>;

export const extraChargeResponseSchema = z.object({
  id: z.uuid(),
  name: z.string(),
  basis: chargeBasisSchema,
  price: minorUnits,
}) satisfies z.ZodType<ExtraChargeResponse>;

export const billingSummaryResponseSchema = z.object({
  currency: z.string(),
  billed: minorUnits,
  collected: minorUnits,
  overdueHomes: z.number().int().nonnegative(),
  overdueAmount: minorUnits,
}) satisfies z.ZodType<BillingSummaryResponse>;

export const teamMemberResponseSchema = z.object({
  userId: z.uuid(),
  name: z.string(),
  role: roleSchema,
}) satisfies z.ZodType<TeamMemberResponse>;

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
  authorName: z.string().nullable(),
  assigneeId: z.uuid().nullable(),
  assigneeName: z.string().nullable(),
  category: ticketCategorySchema,
  urgent: z.boolean(),
  title: z.string(),
  body: z.string(),
  status: ticketStatusSchema,
  createdAt: timestamp,
  updatedAt: timestamp,
}) satisfies z.ZodType<TicketResponse>;

export const ticketUpdateResponseSchema = z.object({
  id: z.uuid(),
  authorId: z.uuid().nullable(),
  authorName: z.string().nullable(),
  helpDesk: z.boolean(),
  reassigned: z.boolean(),
  assigneeId: z.uuid().nullable(),
  assigneeName: z.string().nullable(),
  urgent: z.boolean().nullable(),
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
  people: z.number().int().positive(),
  vehicle: z.string().nullable(),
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
  people: z.number().int().positive(),
  vehicle: z.string().nullable(),
  validFrom: timestamp,
  validUntil: timestamp,
  weekly: weeklyHoursSchema.nullable(),
}) satisfies z.ZodType<GatePassResponse>;

export const passCheckResponseSchema = z.object({
  allowed: z.boolean(),
  refusal: passRefusalSchema.nullable(),
  warning: z.string().nullable(),
  pass: gatePassResponseSchema.nullable(),
}) satisfies z.ZodType<PassCheckResponse>;

export const expectedVisitorResponseSchema = z.object({
  pass: gatePassResponseSchema,
  arrivedAt: timestamp.nullable(),
  warning: z.string().nullable(),
}) satisfies z.ZodType<ExpectedVisitorResponse>;

export const gateSummaryResponseSchema = z.object({
  inside: z.number().int().nonnegative(),
  waiting: z.number().int().nonnegative(),
  denied: z.number().int().nonnegative(),
  expected: z.number().int().nonnegative(),
}) satisfies z.ZodType<GateSummaryResponse>;

export const gateResponseSchema = z.object({
  id: z.uuid(),
  name: z.string(),
  createdAt: timestamp,
  closedAt: timestamp.nullable(),
}) satisfies z.ZodType<GateResponse>;

export const gateRulesSchema = z.object({
  callAfter: z.number().int().positive(),
  askAbsentOwners: z.boolean(),
  leaveAtGate: z.boolean(),
}) satisfies z.ZodType<GateRules>;

export const watchEntryResponseSchema = z.object({
  id: z.uuid(),
  name: z.string(),
  phone: z.string().nullable(),
  reason: z.string(),
  addedBy: z.uuid().nullable(),
  createdAt: timestamp,
}) satisfies z.ZodType<WatchEntryResponse>;

export const visitorRequestResponseSchema = z.object({
  id: z.uuid(),
  householdId: z.uuid(),
  householdLabel: z.string(),
  kind: visitorKindSchema,
  gateId: z.uuid().nullable(),
  visitorName: z.string(),
  phone: z.string().nullable(),
  note: z.string().nullable(),
  status: visitorRequestStatusSchema,
  hasPhoto: z.boolean(),
  createdAt: timestamp,
  decidedAt: timestamp.nullable(),
  decidedBy: z.uuid().nullable(),
  answeredAs: relationSchema.nullable(),
  admittedAt: timestamp.nullable(),
  rungAt: timestamp.nullable(),
  ringFrom: timestamp.nullable(),
  warning: z.string().nullable(),
}) satisfies z.ZodType<VisitorRequestResponse>;

export const visitResponseSchema = z.object({
  id: z.uuid(),
  householdId: z.uuid(),
  householdLabel: z.string(),
  passId: z.uuid().nullable(),
  requestId: z.uuid().nullable(),
  gateId: z.uuid().nullable(),
  admittedBy: z.uuid().nullable(),
  answeredAs: relationSchema.nullable(),
  kind: visitorKindSchema,
  visitorName: z.string(),
  people: z.number().int().positive(),
  enteredAt: timestamp,
  leftAt: timestamp.nullable(),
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

export const homeResultResponseSchema = z.object({
  id: z.uuid(),
  label: z.string(),
  area: z.number().int().nonnegative(),
  residents: z.array(z.string()),
  overdue: z.number().int().nonnegative(),
}) satisfies z.ZodType<HomeResultResponse>;

export const searchResponseSchema = z.object({
  homes: z.array(homeResultResponseSchema),
  neighbors: z.array(neighborResponseSchema),
  tickets: z.array(ticketResponseSchema),
  visitors: z.array(visitorRequestResponseSchema),
  posts: z.array(postResponseSchema),
  amenities: z.array(amenityResponseSchema),
}) satisfies z.ZodType<SearchResponse>;

export const answerTableResponseSchema = z.object({
  columns: z.array(z.string()),
  rows: z.array(z.array(z.string())),
}) satisfies z.ZodType<AnswerTableResponse>;

export const assistantAnswerResponseSchema = z.object({
  text: z.string(),
  tables: z.array(answerTableResponseSchema),
}) satisfies z.ZodType<AssistantAnswerResponse>;
