//! The signed-in caller.

use uuid::Uuid;

use crate::shared::errors::{DomainError, DomainResult};

/// What an account may do. The roles do not contain each other: gate staff cannot read bills, and
/// a resident cannot admit visitors. An administrator may also work at the gate.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Role {
    Administrator,
    Gate,
    Resident,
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
    }
}
