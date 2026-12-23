//! The signed-in caller.

use uuid::Uuid;

use crate::shared::errors::{DomainError, DomainResult};

/// What an account may do. The roles do not contain each other: gate staff cannot read bills, and
/// a resident cannot admit visitors. An administrator may also do the work of the others.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Role {
    Administrator,
    Gate,
    /// A resident who helps to run the community: posts, the help desk and amenities. They read
    /// bills and change none.
    Committee,
    /// Works on the tickets that are assigned to them.
    Maintenance,
    Resident,
}

impl Role {
    pub fn on_help_desk(self) -> bool {
        matches!(
            self,
            Self::Administrator | Self::Committee | Self::Maintenance
        )
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Actor {
    pub user_id: Uuid,
    pub role: Role,
}

impl Actor {
    pub fn is_administrator(&self) -> bool {
        self.role == Role::Administrator
    }

    /// Administrators and committee members.
    pub fn on_committee(&self) -> bool {
        matches!(self.role, Role::Administrator | Role::Committee)
    }

    /// Everybody tickets can be assigned to.
    pub fn on_help_desk(&self) -> bool {
        self.role.on_help_desk()
    }

    /// Administrators and gate staff.
    pub fn is_staff(&self) -> bool {
        matches!(self.role, Role::Administrator | Role::Gate)
    }

    pub fn require_administrator(&self) -> DomainResult<()> {
        if self.is_administrator() {
            Ok(())
        } else {
            Err(DomainError::forbidden("Only an administrator can do this."))
        }
    }

    pub fn require_committee(&self) -> DomainResult<()> {
        if self.on_committee() {
            Ok(())
        } else {
            Err(DomainError::forbidden("Only the committee can do this."))
        }
    }

    pub fn require_staff(&self) -> DomainResult<()> {
        if self.is_staff() {
            Ok(())
        } else {
            Err(DomainError::forbidden("Only gate staff can do this."))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roles_keep_to_their_own_work() {
        let actor = |role| Actor {
            user_id: Uuid::now_v7(),
            role,
        };
        assert!(actor(Role::Administrator).require_administrator().is_ok());
        assert!(actor(Role::Administrator).require_staff().is_ok());
        assert!(actor(Role::Gate).require_administrator().is_err());
        assert!(actor(Role::Gate).require_staff().is_ok());
        assert!(actor(Role::Resident).require_administrator().is_err());
        assert!(actor(Role::Resident).require_staff().is_err());
        assert!(actor(Role::Committee).require_committee().is_ok());
        assert!(actor(Role::Committee).require_administrator().is_err());
        assert!(actor(Role::Committee).require_staff().is_err());
        for role in [Role::Gate, Role::Maintenance, Role::Resident] {
            assert!(actor(role).require_committee().is_err());
        }
    }
}
