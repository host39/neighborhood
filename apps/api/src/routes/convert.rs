//! Core values as their wire forms. The contracts know nothing of core, so the mapping is here.

use std::collections::HashMap;

use axum::Json;
use jiff::civil::{Date, Weekday as CivilDay};
use neighborhood_contracts as wire;
use neighborhood_core as core;
use neighborhood_core::DomainResult;
use uuid::Uuid;

pub type Details<T> = Json<wire::DetailsResponse<T>>;
pub type List<T> = Json<wire::ListResponse<T>>;

pub fn details<T>(data: T) -> Details<T> {
    Json(wire::DetailsResponse { data })
}

pub fn page<T, U>(found: core::PaginatedResult<T>, convert: impl Fn(T) -> U) -> List<U> {
    Json(wire::ListResponse {
        total: found.total,
        items: found.items.into_iter().map(convert).collect(),
    })
}

/// A list that always comes whole.
pub fn whole<T, U>(items: Vec<T>, convert: impl Fn(T) -> U) -> List<U> {
    let total = items.len() as u64;
    page(core::PaginatedResult { items, total }, convert)
}

/// Two functions that map an enum of the contracts to core's and back, variant by variant.
macro_rules! both_ways {
    ($name:ident: $to_core:ident, $to_wire:ident { $($variant:ident),+ $(,)? }) => {
        pub fn $to_core(value: wire::$name) -> core::$name {
            match value {
                $(wire::$name::$variant => core::$name::$variant),+
            }
        }

        pub fn $to_wire(value: core::$name) -> wire::$name {
            match value {
                $(core::$name::$variant => wire::$name::$variant),+
            }
        }
    };
}

both_ways!(TicketStatus: to_ticket_status, ticket_status {
    Open,
    InProgress,
    Waiting,
    Resolved,
    Closed,
});
both_ways!(TicketCategory: to_ticket_category, ticket_category {
    Plumbing,
    Electrical,
    Lifts,
    Amenities,
    Cleaning,
    Security,
    Other,
});
both_ways!(PaymentMethod: to_payment_method, payment_method { Upi, Bank, Cash, Cheque, Other });
both_ways!(ChargeBasis: to_charge_basis, charge_basis { Home, Area });
both_ways!(Relation: to_relation, relation { Owner, Tenant, Family });
both_ways!(VisitorKind: to_visitor_kind, visitor_kind { Guest, Delivery, Cab, Help });

pub fn role(role: core::Role) -> wire::Role {
    match role {
        core::Role::Administrator => wire::Role::Administrator,
        core::Role::Gate => wire::Role::Gate,
        core::Role::Committee => wire::Role::Committee,
        core::Role::Maintenance => wire::Role::Maintenance,
        core::Role::Resident => wire::Role::Resident,
    }
}

pub fn home(home: core::Home) -> wire::HomeResponse {
    wire::HomeResponse {
        id: home.household.id,
        label: home.household.label,
        area: home.household.area,
        relation: relation(home.membership.relation),
        absent: home.membership.absent,
        since: home.since,
    }
}

pub fn household(household: core::Household) -> wire::HouseholdResponse {
    wire::HouseholdResponse {
        id: household.id,
        label: household.label,
        area: household.area,
        created_at: household.created_at,
        archived_at: household.archived_at,
    }
}

pub fn household_details(found: core::HouseholdDetails) -> wire::HouseholdDetailsResponse {
    let member = |member: core::Member| wire::MemberResponse {
        user_id: member.user_id,
        name: member.name,
        relation: relation(member.membership.relation),
        absent: member.membership.absent,
        since: member.since,
    };
    wire::HouseholdDetailsResponse {
        household: household(found.household),
        members: found.members.into_iter().map(member).collect(),
    }
}

pub fn household_choice(household: core::Household) -> wire::HouseholdChoiceResponse {
    wire::HouseholdChoiceResponse {
        id: household.id,
        label: household.label,
    }
}

pub fn rate(rate: core::Rate) -> wire::RateResponse {
    wire::RateResponse {
        month: rate.month.to_string(),
        price: rate.price,
        currency: rate.currency,
    }
}

pub fn to_duty(duty: wire::Duty) -> core::Duty {
    match duty {
        wire::Duty::Committee => core::Duty::Committee,
        wire::Duty::Maintenance => core::Duty::Maintenance,
    }
}

pub fn team_member(account: core::Account) -> wire::TeamMemberResponse {
    wire::TeamMemberResponse {
        user_id: account.id,
        name: account.name,
        role: role(account.role),
    }
}

pub fn terms(terms: core::Terms) -> wire::BillingTerms {
    wire::BillingTerms {
        due_day: terms.due_day,
        late_fee: terms.late_fee,
        reminder_days: terms.reminder_days,
    }
}

pub fn charge(charge: core::ExtraCharge) -> wire::ExtraChargeResponse {
    wire::ExtraChargeResponse {
        id: charge.id,
        name: charge.name,
        basis: charge_basis(charge.basis),
        price: charge.price,
    }
}

pub fn preview(preview: core::IssuePreview) -> wire::BillsPreviewResponse {
    wire::BillsPreviewResponse {
        homes: preview.homes,
        amount: preview.amount,
        smallest: preview.smallest,
        largest: preview.largest,
        currency: preview.currency,
        due_on: preview.due_on,
    }
}

pub fn billing_summary(summary: core::BillingSummary) -> wire::BillingSummaryResponse {
    wire::BillingSummaryResponse {
        currency: summary.currency,
        billed: summary.billed,
        collected: summary.collected,
        overdue_homes: summary.overdue_homes,
        overdue_amount: summary.overdue_amount,
    }
}

/// `today` decides whether the bill is overdue.
pub fn bill(bill: core::Bill, today: Date) -> wire::BillResponse {
    let status = match bill.status(today) {
        core::BillStatus::Due => wire::BillStatus::Due,
        core::BillStatus::Overdue => wire::BillStatus::Overdue,
        core::BillStatus::Paid => wire::BillStatus::Paid,
        core::BillStatus::Void => wire::BillStatus::Void,
    };
    let line = |line: core::BillLine| wire::BillLineResponse {
        name: line.name,
        amount: line.amount,
    };
    let payment = |payment: core::Payment| wire::PaymentResponse {
        paid_on: payment.paid_on,
        method: payment_method(payment.method),
        late_fee: payment.late_fee,
        recorded_at: payment.recorded_at,
    };
    wire::BillResponse {
        status,
        owed: bill.owed(today),
        id: bill.id,
        household_id: bill.household_id,
        household_label: bill.household_label,
        month: bill.month.to_string(),
        area: bill.area,
        price: bill.price,
        currency: bill.currency,
        charges: bill.charges.into_iter().map(line).collect(),
        amount: bill.amount,
        due_on: bill.due_on,
        late_fee: bill.late_fee,
        issued_at: bill.issued_at,
        reminded_at: bill.reminded_at,
        payment: bill.payment.map(payment),
        voided_at: bill.voided_at,
        void_reason: bill.void_reason,
    }
}

pub fn amenity(amenity: core::Amenity) -> wire::AmenityResponse {
    wire::AmenityResponse {
        id: amenity.id,
        name: amenity.name,
        description: amenity.description,
        created_at: amenity.created_at,
        archived_at: amenity.archived_at,
    }
}

pub fn slot(found: core::SlotDetails) -> wire::SlotResponse {
    wire::SlotResponse {
        id: found.slot.id,
        amenity_id: found.slot.amenity_id,
        starts_at: found.slot.starts_at,
        ends_at: found.slot.ends_at,
        capacity: found.slot.capacity,
        reserved: found.reserved,
        reservation_id: found.reservation_id,
    }
}

/// A slot nobody can have reserved yet.
pub fn new_slot(slot: core::Slot) -> wire::SlotResponse {
    self::slot(core::SlotDetails {
        slot,
        reserved: 0,
        reservation_id: None,
    })
}

pub fn reservation(found: core::ReservationDetails) -> wire::ReservationResponse {
    wire::ReservationResponse {
        id: found.reservation.id,
        slot_id: found.reservation.slot_id,
        amenity_id: found.amenity_id,
        amenity_name: found.amenity_name,
        household_id: found.reservation.household_id,
        household_label: found.household_label,
        starts_at: found.starts_at,
        ends_at: found.ends_at,
        created_at: found.reservation.created_at,
        cancelled_at: found.reservation.cancelled_at,
    }
}

pub fn ticket(ticket: core::Ticket, names: &HashMap<Uuid, String>) -> wire::TicketResponse {
    let name = |id: Uuid| names.get(&id).cloned();
    wire::TicketResponse {
        id: ticket.id,
        household_id: ticket.household_id,
        household_label: ticket.household_label,
        author_id: ticket.author_id,
        author_name: name(ticket.author_id),
        assignee_id: ticket.assignee_id,
        assignee_name: ticket.assignee_id.and_then(name),
        category: ticket_category(ticket.category),
        urgent: ticket.urgent,
        title: ticket.title,
        body: ticket.body,
        status: ticket_status(ticket.status),
        created_at: ticket.created_at,
        updated_at: ticket.updated_at,
    }
}

pub fn ticket_details(found: core::TicketDetails) -> wire::TicketDetailsResponse {
    let names = found.names;
    let name = |id: Uuid| names.get(&id).cloned();
    let update = |update: core::TicketUpdate| wire::TicketUpdateResponse {
        id: update.id,
        author_id: update.author_id,
        author_name: update.author_id.and_then(name),
        help_desk: update.help_desk,
        reassigned: update.assignee_id.is_some(),
        assignee_id: update.assignee_id.flatten(),
        assignee_name: update.assignee_id.flatten().and_then(name),
        urgent: update.urgent,
        status: update.status.map(ticket_status),
        body: update.body,
        created_at: update.created_at,
    };
    wire::TicketDetailsResponse {
        ticket: ticket(found.ticket, &names),
        updates: found.updates.into_iter().map(update).collect(),
    }
}

pub fn to_answer(answer: wire::VisitorAnswer) -> core::Answer {
    match answer {
        wire::VisitorAnswer::LetIn => core::Answer::LetIn,
        wire::VisitorAnswer::LeaveAtGate => core::Answer::LeaveAtGate,
        wire::VisitorAnswer::Deny => core::Answer::Deny,
    }
}

pub fn to_weekly(hours: wire::WeeklyHours) -> DomainResult<core::WeeklyWindow> {
    let day = |day| match day {
        wire::Weekday::Monday => CivilDay::Monday,
        wire::Weekday::Tuesday => CivilDay::Tuesday,
        wire::Weekday::Wednesday => CivilDay::Wednesday,
        wire::Weekday::Thursday => CivilDay::Thursday,
        wire::Weekday::Friday => CivilDay::Friday,
        wire::Weekday::Saturday => CivilDay::Saturday,
        wire::Weekday::Sunday => CivilDay::Sunday,
    };
    core::WeeklyWindow::new(
        hours.days.into_iter().map(day).collect(),
        hours.from,
        hours.to,
    )
}

fn weekly(window: core::WeeklyWindow) -> wire::WeeklyHours {
    let day = |day| match day {
        CivilDay::Monday => wire::Weekday::Monday,
        CivilDay::Tuesday => wire::Weekday::Tuesday,
        CivilDay::Wednesday => wire::Weekday::Wednesday,
        CivilDay::Thursday => wire::Weekday::Thursday,
        CivilDay::Friday => wire::Weekday::Friday,
        CivilDay::Saturday => wire::Weekday::Saturday,
        CivilDay::Sunday => wire::Weekday::Sunday,
    };
    wire::WeeklyHours {
        days: window.days.into_iter().map(day).collect(),
        from: window.from,
        to: window.to,
    }
}

pub fn pass(pass: core::Pass) -> wire::PassResponse {
    wire::PassResponse {
        id: pass.id,
        household_id: pass.household_id,
        household_label: pass.household_label,
        created_by: pass.created_by,
        kind: visitor_kind(pass.kind),
        visitor_name: pass.visitor_name,
        people: pass.people,
        vehicle: pass.vehicle,
        code: pass.code,
        valid_from: pass.valid_from,
        valid_until: pass.valid_until,
        weekly: pass.weekly.map(weekly),
        created_at: pass.created_at,
        revoked_at: pass.revoked_at,
        used_at: pass.used_at,
    }
}

pub fn pass_check(found: core::PassAssessment) -> wire::PassCheckResponse {
    let refusal = |refusal| match refusal {
        core::Refusal::Unknown => wire::PassRefusal::Unknown,
        core::Refusal::Revoked => wire::PassRefusal::Revoked,
        core::Refusal::TooEarly => wire::PassRefusal::TooEarly,
        core::Refusal::Expired => wire::PassRefusal::Expired,
        core::Refusal::OutsideHours => wire::PassRefusal::OutsideHours,
        core::Refusal::Used => wire::PassRefusal::Used,
    };
    wire::PassCheckResponse {
        allowed: found.refusal.is_none(),
        refusal: found.refusal.map(refusal),
        warning: found.warning,
        pass: found.pass.map(gate_pass),
    }
}

fn gate_pass(pass: core::Pass) -> wire::GatePassResponse {
    wire::GatePassResponse {
        id: pass.id,
        household_id: pass.household_id,
        household_label: pass.household_label,
        kind: visitor_kind(pass.kind),
        visitor_name: pass.visitor_name,
        people: pass.people,
        vehicle: pass.vehicle,
        valid_from: pass.valid_from,
        valid_until: pass.valid_until,
        weekly: pass.weekly.map(weekly),
    }
}

pub fn expected_visitor(visitor: core::ExpectedVisitor) -> wire::ExpectedVisitorResponse {
    wire::ExpectedVisitorResponse {
        pass: gate_pass(visitor.pass),
        arrived_at: visitor.arrived_at,
        warning: visitor.warning,
    }
}

pub fn gate_summary(summary: core::GateSummary) -> wire::GateSummaryResponse {
    wire::GateSummaryResponse {
        inside: summary.inside,
        waiting: summary.waiting,
        denied: summary.denied,
        expected: summary.expected,
    }
}

pub fn gate(gate: core::Gate) -> wire::GateResponse {
    wire::GateResponse {
        id: gate.id,
        name: gate.name,
        created_at: gate.created_at,
        closed_at: gate.closed_at,
    }
}

pub fn gate_rules(rules: core::GateRules) -> wire::GateRules {
    wire::GateRules {
        call_after: rules.call_after,
        ask_absent_owners: rules.ask_absent_owners,
        leave_at_gate: rules.leave_at_gate,
    }
}

pub fn to_gate_rules(rules: wire::GateRules) -> core::GateRules {
    core::GateRules {
        call_after: rules.call_after,
        ask_absent_owners: rules.ask_absent_owners,
        leave_at_gate: rules.leave_at_gate,
    }
}

pub fn watch_entry(entry: core::WatchEntry) -> wire::WatchEntryResponse {
    wire::WatchEntryResponse {
        id: entry.id,
        name: entry.name,
        phone: entry.phone,
        reason: entry.reason,
        added_by: entry.added_by,
        created_at: entry.created_at,
    }
}

pub fn search_results(found: core::SearchResults) -> wire::SearchResponse {
    let home = |found: core::HomeResult| wire::HomeResultResponse {
        id: found.home.household.id,
        label: found.home.household.label,
        area: found.home.household.area,
        residents: found.home.residents,
        overdue: found.overdue,
    };
    let names = found.ticket_names;
    wire::SearchResponse {
        homes: found.homes.into_iter().map(home).collect(),
        neighbors: found.neighbors.into_iter().map(neighbor).collect(),
        tickets: found
            .tickets
            .into_iter()
            .map(|found| ticket(found, &names))
            .collect(),
        visitors: found.visitors.into_iter().map(visitor_request).collect(),
        posts: found.posts.into_iter().map(post).collect(),
        amenities: found.amenities.into_iter().map(amenity).collect(),
    }
}

pub fn visitor_request(view: core::RequestView) -> wire::VisitorRequestResponse {
    let core::RequestView {
        request,
        status,
        ring_from,
        warning,
    } = view;
    let decision = request.decision;
    wire::VisitorRequestResponse {
        id: request.id,
        household_id: request.household_id,
        household_label: request.household_label,
        kind: visitor_kind(request.kind),
        visitor_name: request.visitor_name,
        gate_id: request.gate_id,
        phone: request.phone,
        note: request.note,
        status: match status {
            core::RequestStatus::Pending => wire::VisitorRequestStatus::Pending,
            core::RequestStatus::Approved => wire::VisitorRequestStatus::Approved,
            core::RequestStatus::LeftAtGate => wire::VisitorRequestStatus::LeftAtGate,
            core::RequestStatus::Denied => wire::VisitorRequestStatus::Denied,
            core::RequestStatus::Expired => wire::VisitorRequestStatus::Expired,
            core::RequestStatus::Admitted => wire::VisitorRequestStatus::Admitted,
        },
        has_photo: request.has_photo,
        created_at: request.created_at,
        decided_at: decision.map(|decision| decision.at),
        decided_by: decision.and_then(|decision| decision.by),
        answered_as: decision.map(|decision| relation(decision.answered_as)),
        admitted_at: request.admitted_at,
        rung_at: request.rung_at,
        ring_from,
        warning,
    }
}

pub fn visit(visit: core::Visit) -> wire::VisitResponse {
    wire::VisitResponse {
        id: visit.id,
        household_id: visit.household_id,
        household_label: visit.household_label,
        pass_id: visit.pass_id,
        request_id: visit.request_id,
        gate_id: visit.gate_id,
        admitted_by: visit.admitted_by,
        answered_as: visit.answered_as.map(relation),
        kind: visitor_kind(visit.kind),
        visitor_name: visit.visitor_name,
        people: visit.people,
        entered_at: visit.entered_at,
        left_at: visit.left_at,
    }
}

pub fn contact_settings(settings: core::ContactSettings) -> wire::ContactSettingsResponse {
    wire::ContactSettingsResponse {
        messages: settings.messages,
        calls: settings.calls,
        announcements: settings.announcements,
        tickets: settings.tickets,
        phone: settings.phone,
    }
}

pub fn neighbor(neighbor: core::Neighbor) -> wire::NeighborResponse {
    wire::NeighborResponse {
        user_id: neighbor.user_id,
        name: neighbor.name,
        households: neighbor.households,
        accepts_messages: neighbor.accepts_messages,
        phone: neighbor.phone,
        blocked: neighbor.blocked,
        followed: neighbor.followed,
    }
}

pub fn message(message: core::Message) -> wire::MessageResponse {
    wire::MessageResponse {
        id: message.content.id,
        sender_id: message.sender_id,
        recipient_id: message.recipient_id,
        group_id: message.content.group_id,
        kid: message.content.kid,
        sealed: message.content.sealed,
        created_at: message.created_at,
        read_at: message.read_at,
    }
}

pub fn conversation(conversation: core::Conversation) -> wire::ConversationResponse {
    wire::ConversationResponse {
        user_id: conversation.user_id,
        name: conversation.name,
        last: message(conversation.last),
        unread: conversation.unread,
    }
}

pub fn post(view: core::PostView) -> wire::PostResponse {
    wire::PostResponse {
        id: view.post.id,
        author_id: view.post.author_id,
        author_name: view.author_name,
        announcement: view.post.announcement,
        title: view.post.title,
        body: view.post.body,
        created_at: view.post.created_at,
    }
}

/// `news` as `caller`, whom it concerns, hears it.
pub fn live_event(news: &core::News, caller: &core::Actor) -> wire::LiveEvent {
    match news {
        core::News::Notification(notification) => wire::LiveEvent::Notification {
            notification: self::notification(notification.clone()),
        },
        core::News::VisitorAnswer { request_id, answer } => wire::LiveEvent::VisitorAnswer {
            request_id: *request_id,
            status: match answer {
                core::Answer::LetIn => wire::VisitorRequestStatus::Approved,
                core::Answer::LeaveAtGate => wire::VisitorRequestStatus::LeftAtGate,
                core::Answer::Deny => wire::VisitorRequestStatus::Denied,
            },
        },
        core::News::Message {
            sender_id,
            recipient_id,
        } => wire::LiveEvent::Message {
            user_id: if *sender_id == caller.user_id {
                *recipient_id
            } else {
                *sender_id
            },
        },
    }
}

pub fn notification(notification: core::Notification) -> wire::NotificationResponse {
    wire::NotificationResponse {
        id: notification.id,
        kind: match notification.kind {
            core::NotificationKind::Announcement => wire::NotificationKind::Announcement,
            core::NotificationKind::Post => wire::NotificationKind::Post,
            core::NotificationKind::VisitorRequest => wire::NotificationKind::VisitorRequest,
            core::NotificationKind::Ticket => wire::NotificationKind::Ticket,
            core::NotificationKind::Bill => wire::NotificationKind::Bill,
            core::NotificationKind::BillReminder => wire::NotificationKind::BillReminder,
            core::NotificationKind::ReservationCancelled => {
                wire::NotificationKind::ReservationCancelled
            }
        },
        subject_id: notification.subject_id,
        created_at: notification.created_at,
        read_at: notification.read_at,
    }
}
