//! The help desk: requests residents raise and administrators handle.

mod entities;
mod repository;
mod service;

pub use crate::domains::ticket::entities::{
    Ticket, TicketDetails, TicketFilter, TicketStatus, TicketUpdate,
};
pub use crate::domains::ticket::repository::TicketRepository;
pub use crate::domains::ticket::service::TicketService;
