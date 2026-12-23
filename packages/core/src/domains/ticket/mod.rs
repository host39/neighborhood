//! The help desk: tickets residents raise and the committee answers, or hands to somebody.

mod entities;
mod repository;
mod service;

pub use crate::domains::ticket::entities::{
    NewTicket, Ticket, TicketCategory, TicketChange, TicketDetails, TicketFilter, TicketPart,
    TicketScope, TicketStatus, TicketUpdate,
};
pub use crate::domains::ticket::repository::TicketRepository;
pub use crate::domains::ticket::service::TicketService;
