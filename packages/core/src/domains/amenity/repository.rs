use async_trait::async_trait;
use jiff::Timestamp;
use uuid::Uuid;

use crate::domains::amenity::entities::{
    Amenity, AmenityChange, Reservation, ReservationDetails, ReservationFilter, ReserveOutcome,
    Slot, SlotDetails,
};
use crate::shared::errors::DomainResult;
use crate::shared::types::{PaginatedResult, PaginationOptions};

#[async_trait]
pub trait AmenityRepository: Send + Sync {
    /// By name.
    async fn list(
        &self,
        archived: bool,
        query: Option<&str>,
        page: PaginationOptions,
    ) -> DomainResult<PaginatedResult<Amenity>>;

    async fn get(&self, id: Uuid) -> DomainResult<Option<Amenity>>;

    async fn insert(&self, amenity: &Amenity) -> DomainResult<()>;

    /// Applies the fields that are set; an empty description removes it.
    async fn update(
        &self,
        id: Uuid,
        change: &AmenityChange,
        now: Timestamp,
    ) -> DomainResult<Option<Amenity>>;

    /// Saves all of `slots`, or none and `false` when one overlaps a published slot.
    async fn publish(&self, amenity_id: Uuid, slots: &[Slot]) -> DomainResult<bool>;

    /// Published slots that overlap `from` to `to`, by time, with the standing reservation of any
    /// of `households`.
    async fn slots(
        &self,
        amenity_id: Uuid,
        from: Timestamp,
        to: Timestamp,
        households: &[Uuid],
    ) -> DomainResult<Vec<SlotDetails>>;

    async fn slot(&self, id: Uuid) -> DomainResult<Option<Slot>>;

    /// Withdraws a slot, cancels its reservations and tells the members of the households that
    /// had them. `false` when it was withdrawn already.
    async fn withdraw(&self, id: Uuid, now: Timestamp) -> DomainResult<bool>;

    /// Saves the reservation if the slot has a place left, one request at a time for each slot.
    async fn reserve(&self, reservation: &Reservation) -> DomainResult<ReserveOutcome>;

    /// By start time, soonest first for upcoming ones and latest first otherwise.
    async fn reservations(
        &self,
        filter: &ReservationFilter,
        page: PaginationOptions,
    ) -> DomainResult<PaginatedResult<ReservationDetails>>;

    async fn reservation(&self, id: Uuid) -> DomainResult<Option<ReservationDetails>>;

    /// `false` when it was cancelled already.
    async fn cancel(&self, id: Uuid, now: Timestamp) -> DomainResult<bool>;
}
