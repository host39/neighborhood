//! Registry of application tables and what the `readonly` role may read from them.
//!
//! Register each table as domains are added so readonly grants stay in sync. `migrate` revokes
//! `SELECT` on every table, then grants it back only for tables listed here.

/// A column the readonly role must not read, with the reason (for example a secret or token).
#[derive(Clone, Copy, Debug)]
pub struct OmittedColumn {
    pub name: &'static str,
    pub reason: &'static str,
}

#[derive(Clone, Copy, Debug)]
pub struct TableDoc {
    pub name: &'static str,
    pub summary: &'static str,
    pub omitted_columns: &'static [OmittedColumn],
}

/// Left out on purpose: `messages`, `watch_list`, `visitor_photos`, `neighbor_ties` (who blocked whom) and
/// `notifications` are nobody's business but the people's they are about, and whoever knows a row
/// of `push_subscriptions` can send to that device.
pub const SCHEMA_TABLES: &[TableDoc] = &[
    TableDoc {
        name: "households",
        summary: "Homes with their area",
        omitted_columns: &[],
    },
    TableDoc {
        name: "household_members",
        summary: "Who lives where",
        omitted_columns: &[],
    },
    TableDoc {
        name: "duties",
        summary: "Committee members and maintenance staff",
        omitted_columns: &[],
    },
    TableDoc {
        name: "billing_terms",
        summary: "When bills are due and what being late costs",
        omitted_columns: &[],
    },
    TableDoc {
        name: "extra_charges",
        summary: "What new bills have on top of the maintenance",
        omitted_columns: &[],
    },
    TableDoc {
        name: "maintenance_rates",
        summary: "Price of a square foot by month",
        omitted_columns: &[],
    },
    TableDoc {
        name: "bills",
        summary: "Issued maintenance bills",
        omitted_columns: &[],
    },
    TableDoc {
        name: "amenities",
        summary: "Shared places",
        omitted_columns: &[],
    },
    TableDoc {
        name: "amenity_slots",
        summary: "Times an amenity can be reserved for",
        omitted_columns: &[],
    },
    TableDoc {
        name: "reservations",
        summary: "Slots households reserved",
        omitted_columns: &[],
    },
    TableDoc {
        name: "tickets",
        summary: "Help-desk tickets",
        omitted_columns: &[
            OmittedColumn {
                name: "title",
                reason: "private",
            },
            OmittedColumn {
                name: "body",
                reason: "private",
            },
        ],
    },
    TableDoc {
        name: "ticket_updates",
        summary: "History of tickets",
        omitted_columns: &[OmittedColumn {
            name: "body",
            reason: "private",
        }],
    },
    TableDoc {
        name: "gates",
        summary: "Ways into the community",
        omitted_columns: &[],
    },
    TableDoc {
        name: "gate_rules",
        summary: "How the gate asks residents",
        omitted_columns: &[],
    },
    TableDoc {
        name: "passes",
        summary: "Passes for visitors",
        omitted_columns: &[
            OmittedColumn {
                name: "code",
                reason: "lets somebody in",
            },
            OmittedColumn {
                name: "visitor_name",
                reason: "private",
            },
            OmittedColumn {
                name: "vehicle",
                reason: "private",
            },
        ],
    },
    TableDoc {
        name: "visitor_requests",
        summary: "Visitors who asked at the gate",
        omitted_columns: &[
            OmittedColumn {
                name: "visitor_name",
                reason: "private",
            },
            OmittedColumn {
                name: "phone",
                reason: "private",
            },
            OmittedColumn {
                name: "note",
                reason: "private",
            },
        ],
    },
    TableDoc {
        name: "visits",
        summary: "Visitors who came in",
        omitted_columns: &[OmittedColumn {
            name: "visitor_name",
            reason: "private",
        }],
    },
    TableDoc {
        name: "contact_settings",
        summary: "Who may contact a person",
        omitted_columns: &[OmittedColumn {
            name: "phone",
            reason: "private",
        }],
    },
    TableDoc {
        name: "posts",
        summary: "Posts and announcements",
        omitted_columns: &[],
    },
];
