use crate::shared::labels::labels;

/// A job on top of an ordinary account. Administrators and gate staff have roles of their own.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Duty {
    Committee,
    Maintenance,
}

labels!(Duty {
    Committee => "committee",
    Maintenance => "maintenance",
});
