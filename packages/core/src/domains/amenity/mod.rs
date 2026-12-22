//! Shared spaces, the slots an administrator publishes for them, and residents' reservations.

mod entities;
mod repository;
mod service;

pub use crate::domains::amenity::entities::{
    Amenity, AmenityChange, NewSlot, Reservation, ReservationDetails, ReservationFilter,
    ReserveOutcome, Slot, SlotDetails,
};
pub use crate::domains::amenity::repository::AmenityRepository;
pub use crate::domains::amenity::service::AmenityService;
