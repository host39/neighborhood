use std::sync::Arc;

use jiff::Timestamp;
use uuid::Uuid;

use crate::domains::amenity::entities::{
    Amenity, AmenityChange, NewSlot, Reservation, ReservationDetails, ReservationFilter,
    ReserveOutcome, Slot, SlotDetails,
};
use crate::domains::amenity::repository::AmenityRepository;
use crate::domains::household::Residency;
use crate::ports::clock::Clock;
use crate::shared::actor::Actor;
use crate::shared::errors::{DomainError, DomainResult};
use crate::shared::types::{PaginatedResult, PaginationOptions};

const RANGE_HOURS_MAX: i64 = 62 * 24;

pub struct AmenityService {
    amenities: Arc<dyn AmenityRepository>,
    residency: Residency,
    clock: Arc<dyn Clock>,
}

impl AmenityService {
    pub fn new(
        amenities: Arc<dyn AmenityRepository>,
        residency: Residency,
        clock: Arc<dyn Clock>,
    ) -> Self {
        Self {
            amenities,
            residency,
            clock,
        }
    }

    /// Only the committee sees archived amenities.
    pub async fn list(
        &self,
        actor: &Actor,
        archived: bool,
        query: Option<&str>,
        page: PaginationOptions,
    ) -> DomainResult<PaginatedResult<Amenity>> {
        self.residency.require_community(actor).await?;
        self.amenities
            .list(archived && actor.on_committee(), query, page)
            .await
    }

    pub async fn create(
        &self,
        actor: &Actor,
        name: &str,
        description: Option<&str>,
    ) -> DomainResult<Amenity> {
        actor.require_committee()?;
        let amenity = Amenity::new(name, description, self.clock.now())?;
        self.amenities.insert(&amenity).await?;
        Ok(amenity)
    }

    pub async fn update(
        &self,
        actor: &Actor,
        id: Uuid,
        change: AmenityChange,
    ) -> DomainResult<Amenity> {
        actor.require_committee()?;
        let change = change.validate()?;
        self.amenities
            .update(id, &change, self.clock.now())
            .await?
            .ok_or_else(|| DomainError::not_found("Amenity", id.to_string()))
    }

    pub async fn publish(
        &self,
        actor: &Actor,
        amenity_id: Uuid,
        slots: Vec<NewSlot>,
    ) -> DomainResult<Vec<Slot>> {
        actor.require_committee()?;
        self.visible(actor, amenity_id).await?;
        let slots = Slot::publish(amenity_id, slots, self.clock.now())?;
        if !self.amenities.publish(amenity_id, &slots).await? {
            return Err(DomainError::business_rule(
                "One of these slots overlaps a published one.",
                "SLOT_OVERLAPS",
            ));
        }
        Ok(slots)
    }

    pub async fn slots(
        &self,
        actor: &Actor,
        amenity_id: Uuid,
        from: Timestamp,
        to: Timestamp,
    ) -> DomainResult<Vec<SlotDetails>> {
        self.residency.require_community(actor).await?;
        self.visible(actor, amenity_id).await?;
        if to <= from || to.duration_since(from).as_hours() > RANGE_HOURS_MAX {
            return Err(
                DomainError::validation("Ask for a range of at most 62 days.").with_field("to"),
            );
        }
        let homes = self.residency.homes(actor).await?;
        let households: Vec<Uuid> = homes.iter().map(|home| home.household.id).collect();
        self.amenities
            .slots(amenity_id, from, to, &households)
            .await
    }

    /// Withdraws a slot that has not ended. The households that reserved it are told.
    pub async fn withdraw(&self, actor: &Actor, slot_id: Uuid) -> DomainResult<()> {
        actor.require_committee()?;
        let now = self.clock.now();
        let slot = self.slot(slot_id).await?;
        if slot.ends_at <= now {
            return Err(DomainError::business_rule(
                "This slot is over.",
                "SLOT_OVER",
            ));
        }
        if self.amenities.withdraw(slot_id, now).await? {
            Ok(())
        } else {
            Err(DomainError::not_found("Slot", slot_id.to_string()))
        }
    }

    pub async fn reserve(
        &self,
        actor: &Actor,
        slot_id: Uuid,
        household_id: Uuid,
    ) -> DomainResult<ReservationDetails> {
        self.residency.require_home(actor, household_id).await?;
        let now = self.clock.now();
        let slot = self.slot(slot_id).await?;
        if slot.starts_at <= now {
            return Err(DomainError::business_rule(
                "This slot has started.",
                "SLOT_STARTED",
            ));
        }
        let reservation = Reservation {
            id: Uuid::now_v7(),
            slot_id,
            household_id,
            created_at: now,
            cancelled_at: None,
        };
        match self.amenities.reserve(&reservation).await? {
            ReserveOutcome::Reserved => self.reservation(reservation.id).await,
            ReserveOutcome::Full => Err(DomainError::business_rule(
                "This slot is fully booked.",
                "SLOT_FULL",
            )),
            ReserveOutcome::Repeated => Err(DomainError::business_rule(
                "Your household has reserved this slot.",
                "SLOT_RESERVED",
            )),
            ReserveOutcome::Gone => Err(DomainError::not_found("Slot", slot_id.to_string())),
        }
    }

    /// The committee sees every reservation, residents those of their households.
    pub async fn reservations(
        &self,
        actor: &Actor,
        upcoming: bool,
        page: PaginationOptions,
    ) -> DomainResult<PaginatedResult<ReservationDetails>> {
        let households = if actor.on_committee() {
            None
        } else {
            self.residency.require_resident(actor).await?;
            let homes = self.residency.homes(actor).await?;
            Some(homes.iter().map(|home| home.household.id).collect())
        };
        let filter = ReservationFilter {
            households,
            upcoming: upcoming.then(|| self.clock.now()),
        };
        self.amenities.reservations(&filter, page).await
    }

    pub async fn cancel(&self, actor: &Actor, id: Uuid) -> DomainResult<()> {
        let missing = || DomainError::not_found("Reservation", id.to_string());
        let found = self.amenities.reservation(id).await?.ok_or_else(missing)?;
        if !actor.on_committee() {
            let homes = self.residency.homes(actor).await?;
            if !homes
                .iter()
                .any(|home| home.household.id == found.reservation.household_id)
            {
                return Err(missing());
            }
        }
        let now = self.clock.now();
        if found.starts_at <= now {
            return Err(DomainError::business_rule(
                "This slot has started.",
                "SLOT_STARTED",
            ));
        }
        if self.amenities.cancel(id, now).await? {
            Ok(())
        } else {
            Err(DomainError::business_rule(
                "This reservation is cancelled already.",
                "RESERVATION_CANCELLED",
            ))
        }
    }

    async fn visible(&self, actor: &Actor, id: Uuid) -> DomainResult<Amenity> {
        self.amenities
            .get(id)
            .await?
            .filter(|amenity| amenity.archived_at.is_none() || actor.on_committee())
            .ok_or_else(|| DomainError::not_found("Amenity", id.to_string()))
    }

    async fn slot(&self, id: Uuid) -> DomainResult<Slot> {
        self.amenities
            .slot(id)
            .await?
            .ok_or_else(|| DomainError::not_found("Slot", id.to_string()))
    }

    async fn reservation(&self, id: Uuid) -> DomainResult<ReservationDetails> {
        self.amenities
            .reservation(id)
            .await?
            .ok_or_else(|| DomainError::not_found("Reservation", id.to_string()))
    }
}
