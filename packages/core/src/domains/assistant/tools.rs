use std::sync::Arc;

use jiff::Timestamp;
use jiff::civil::Date;
use jiff::tz::TimeZone;
use serde_json::{Map, Value, json};

use crate::domains::amenity::AmenityService;
use crate::domains::assistant::model::{ToolCall, ToolSpec};
use crate::domains::billing::{Bill, BillStatus, BillingService, Month, Standing};
use crate::domains::community::CommunityService;
use crate::domains::gate::GateService;
use crate::domains::household::HouseholdService;
use crate::domains::ticket::TicketService;
use crate::shared::actor::Actor;
use crate::shared::constants::MAX_PAGE_SIZE;
use crate::shared::errors::{DomainError, DomainResult};
use crate::shared::types::PaginationOptions;

const COLUMNS_MAX: usize = 6;
const ROWS_MAX: usize = 200;

/// Rows the model shows next to its answer.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AnswerTable {
    pub columns: Vec<String>,
    /// Each as long as `columns`.
    pub rows: Vec<Vec<String>>,
}

/// What the model may look up. Every tool reads through a service as the person who asks.
pub struct Tools {
    pub households: Arc<HouseholdService>,
    pub billing: Arc<BillingService>,
    pub tickets: Arc<TicketService>,
    pub gate: Arc<GateService>,
    pub amenities: Arc<AmenityService>,
    pub community: Arc<CommunityService>,
    pub zone: TimeZone,
}

impl Tools {
    pub fn today(&self) -> Date {
        self.billing.today()
    }

    pub fn specs() -> Vec<ToolSpec> {
        let query = json!({ "type": "string", "description": "Part of a name, label or text" });
        let page = json!({ "type": "integer", "minimum": 1, "description": "100 rows a page" });
        let month = json!({ "type": "string", "description": "A month as YYYY-MM" });
        let spec = |name, description, properties: Value| ToolSpec {
            name,
            description,
            parameters: json!({ "type": "object", "properties": properties }),
        };
        vec![
            spec(
                "homes",
                "Homes with their area in square feet and the people who belong to them.",
                json!({ "query": query, "page": page }),
            ),
            spec(
                "billing_by_home",
                "For every home that has had a bill: how many bills were late (paid after the due \
                 date, or overdue now), how many are overdue now, and what it owes. Use it to \
                 compare or count homes.",
                json!({ "late_since": month }),
            ),
            spec(
                "bills",
                "Single bills with their amount, due date and payment, newest month first.",
                json!({
                    "month": month,
                    "standing": { "type": "string", "enum": ["unpaid", "overdue", "paid"] },
                    "page": page,
                }),
            ),
            spec(
                "tickets",
                "Help desk tickets, urgent ones first and then the last changed.",
                json!({
                    "query": query,
                    "unresolved": { "type": "boolean", "description": "Only those still open" },
                    "page": page,
                }),
            ),
            spec(
                "visitor_requests",
                "Visitors without a pass whom the gate asked a home about, newest first, and what \
                 the home answered.",
                json!({ "query": query, "page": page }),
            ),
            spec(
                "visits",
                "Who came in, with or without a pass, newest first.",
                json!({ "page": page }),
            ),
            spec(
                "bookings",
                "Bookings of amenities that have not ended.",
                json!({ "page": page }),
            ),
            spec(
                "posts",
                "Announcements and posts, newest first.",
                json!({ "query": query, "page": page }),
            ),
            ToolSpec {
                name: "show_table",
                description: "Shows a table under your answer.",
                parameters: json!({
                    "type": "object",
                    "properties": {
                        "columns": { "type": "array", "items": { "type": "string" } },
                        "rows": {
                            "type": "array",
                            "items": { "type": "array", "items": { "type": "string" } },
                        },
                    },
                    "required": ["columns", "rows"],
                }),
            },
        ]
    }

    /// The result for the model. A call it got wrong is answered with what was wrong, so it can
    /// try again; only a failure of the server ends the conversation.
    pub async fn run(
        &self,
        actor: &Actor,
        call: &ToolCall,
        tables: &mut Vec<AnswerTable>,
    ) -> DomainResult<String> {
        let arguments: Map<String, Value> =
            serde_json::from_str(&call.arguments).unwrap_or_default();
        let found = if call.name == "show_table" {
            table(&arguments).map(|table| {
                tables.push(table);
                json!("Shown.")
            })
        } else {
            self.look_up(actor, &call.name, &arguments).await
        };
        match found {
            Ok(found) => Ok(found.to_string()),
            Err(error @ DomainError::Internal { .. }) => Err(error),
            Err(error) => Ok(json!({ "error": error.to_string() }).to_string()),
        }
    }

    async fn look_up(
        &self,
        actor: &Actor,
        name: &str,
        arguments: &Map<String, Value>,
    ) -> DomainResult<Value> {
        let query = word(arguments, "query").map(str::to_lowercase);
        let query = query.as_deref();
        let page = page(arguments)?;
        match name {
            "homes" => {
                let found = self.households.registry(actor, query, page).await?;
                Ok(listed(
                    found.total,
                    found.items.iter().map(|home| {
                        json!({
                            "home": home.household.label,
                            "area": home.household.area,
                            "people": home.residents,
                        })
                    }),
                ))
            }
            "billing_by_home" => {
                let homes = self
                    .billing
                    .homes(actor, month(arguments, "late_since")?)
                    .await?;
                Ok(listed(
                    homes.len() as u64,
                    homes.iter().map(|home| {
                        json!({
                            "home": home.household_label,
                            "late": home.late,
                            "overdue": home.overdue,
                            "owed": money(home.owed, &home.currency),
                        })
                    }),
                ))
            }
            "bills" => {
                let standing = match word(arguments, "standing") {
                    None => None,
                    Some("unpaid") => Some(Standing::Unpaid),
                    Some("overdue") => Some(Standing::Overdue(self.today())),
                    Some("paid") => Some(Standing::Paid),
                    Some(_) => return Err(wrong("standing is unpaid, overdue or paid.")),
                };
                let month = month(arguments, "month")?;
                let found = self
                    .billing
                    .list(actor, None, month, standing, page)
                    .await?;
                let today = self.today();
                Ok(listed(
                    found.total,
                    found.items.iter().map(|bill| described(bill, today)),
                ))
            }
            "tickets" => {
                let unresolved = arguments.get("unresolved") == Some(&Value::Bool(true));
                let (found, names) = self
                    .tickets
                    .list(actor, None, None, unresolved, query, page)
                    .await?;
                Ok(listed(
                    found.total,
                    found.items.iter().map(|ticket| {
                        json!({
                            "title": ticket.title,
                            "text": ticket.body,
                            "home": ticket.household_label,
                            "category": ticket.category.as_str(),
                            "status": ticket.status.as_str(),
                            "urgent": ticket.urgent,
                            "raised_by": names.get(&ticket.author_id),
                            "assigned_to": ticket.assignee_id.and_then(|id| names.get(&id)),
                            "raised": self.time(ticket.created_at),
                            "changed": self.time(ticket.updated_at),
                        })
                    }),
                ))
            }
            "visitor_requests" => {
                let found = self.gate.requests(actor, false, query, page).await?;
                Ok(listed(
                    found.total,
                    found.items.iter().map(|view| {
                        json!({
                            "visitor": view.request.visitor_name,
                            "kind": view.request.kind.as_str(),
                            "home": view.request.household_label,
                            "note": view.request.note,
                            "status": view.status.as_str(),
                            "arrived": self.time(view.request.created_at),
                        })
                    }),
                ))
            }
            "visits" => {
                let found = self.gate.visits(actor, page).await?;
                Ok(listed(
                    found.total,
                    found.items.iter().map(|visit| {
                        json!({
                            "visitor": visit.visitor_name,
                            "kind": visit.kind.as_str(),
                            "people": visit.people,
                            "home": visit.household_label,
                            "with_pass": visit.pass_id.is_some(),
                            "entered": self.time(visit.entered_at),
                            "left": visit.left_at.map(|at| self.time(at)),
                        })
                    }),
                ))
            }
            "bookings" => {
                let found = self.amenities.reservations(actor, true, page).await?;
                Ok(listed(
                    found.total,
                    found.items.iter().map(|booking| {
                        json!({
                            "amenity": booking.amenity_name,
                            "home": booking.household_label,
                            "from": self.time(booking.starts_at),
                            "to": self.time(booking.ends_at),
                        })
                    }),
                ))
            }
            "posts" => {
                let found = self.community.posts(actor, query, page).await?;
                Ok(listed(
                    found.total,
                    found.items.iter().map(|view| {
                        json!({
                            "title": view.post.title,
                            "text": view.post.body,
                            "by": view.author_name,
                            "announcement": view.post.announcement,
                            "posted": self.time(view.post.created_at),
                        })
                    }),
                ))
            }
            _ => Err(wrong("There is no such tool.")),
        }
    }

    fn time(&self, at: Timestamp) -> String {
        self.zone
            .to_datetime(at)
            .strftime("%Y-%m-%d %H:%M")
            .to_string()
    }
}

fn described(bill: &Bill, today: Date) -> Value {
    let status = match bill.status(today) {
        BillStatus::Due => "due",
        BillStatus::Overdue => "overdue",
        BillStatus::Paid => "paid",
        BillStatus::Void => "withdrawn",
    };
    json!({
        "home": bill.household_label,
        "month": bill.month.to_string(),
        "amount": money(bill.amount, &bill.currency),
        "status": status,
        "due_on": bill.due_on.to_string(),
        "paid_on": bill.payment.as_ref().map(|payment| payment.paid_on.to_string()),
        "owed": money(bill.owed(today), &bill.currency),
    })
}

fn listed(total: u64, rows: impl Iterator<Item = Value>) -> Value {
    json!({ "total": total, "rows": rows.collect::<Vec<_>>() })
}

fn wrong(message: &str) -> DomainError {
    DomainError::validation(message)
}

/// A text argument. Models often send an empty one for "none".
fn word<'a>(arguments: &'a Map<String, Value>, name: &str) -> Option<&'a str> {
    let value = arguments.get(name)?.as_str()?.trim();
    (!value.is_empty()).then_some(value)
}

fn month(arguments: &Map<String, Value>, name: &str) -> DomainResult<Option<Month>> {
    word(arguments, name).map(str::parse).transpose()
}

fn page(arguments: &Map<String, Value>) -> DomainResult<PaginationOptions> {
    let page = arguments.get("page").and_then(Value::as_u64).unwrap_or(1);
    let skipped = page.saturating_sub(1).saturating_mul(MAX_PAGE_SIZE.into());
    let offset = u32::try_from(skipped).map_err(|_| wrong("There is no such page."))?;
    PaginationOptions::new(Some(MAX_PAGE_SIZE), Some(offset))
}

fn table(arguments: &Map<String, Value>) -> DomainResult<AnswerTable> {
    let cell = |value: &Value| match value {
        Value::String(text) => text.clone(),
        Value::Null => String::new(),
        other => other.to_string(),
    };
    let list = |value: &Value| -> Option<Vec<String>> {
        Some(value.as_array()?.iter().map(cell).collect())
    };
    let columns = arguments.get("columns").and_then(list).unwrap_or_default();
    let rows: Option<Vec<Vec<String>>> = arguments
        .get("rows")
        .and_then(Value::as_array)
        .and_then(|rows| rows.iter().map(list).collect());
    let rows = rows.unwrap_or_default();
    if !(1..=COLUMNS_MAX).contains(&columns.len()) || !(1..=ROWS_MAX).contains(&rows.len()) {
        return Err(DomainError::validation(format!(
            "Give 1 to {COLUMNS_MAX} columns and 1 to {ROWS_MAX} rows."
        )));
    }
    if rows.iter().any(|row| row.len() != columns.len()) {
        return Err(wrong("Give every row one cell for each column."));
    }
    Ok(AnswerTable { columns, rows })
}

/// An amount in minor units the way people write it, for example `4860.00 INR`.
fn money(amount: u64, currency: &str) -> String {
    let digits = match currency {
        "BIF" | "CLP" | "DJF" | "GNF" | "ISK" | "JPY" | "KMF" | "KRW" | "PYG" | "RWF" | "UGX"
        | "VND" | "VUV" | "XAF" | "XOF" | "XPF" => 0,
        "BHD" | "IQD" | "JOD" | "KWD" | "LYD" | "OMR" | "TND" => 3,
        _ => 2_usize,
    };
    if digits == 0 {
        return format!("{amount} {currency}");
    }
    let unit = 10_u64.pow(digits as u32);
    format!("{}.{:0digits$} {currency}", amount / unit, amount % unit)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_amounts_the_way_people_do() {
        assert_eq!(money(486_005, "INR"), "4860.05 INR");
        assert_eq!(money(500, "JPY"), "500 JPY");
        assert_eq!(money(1_020, "KWD"), "1.020 KWD");
    }

    #[test]
    fn shows_only_tables_whose_rows_fit_the_columns() {
        let arguments = |value: Value| value.as_object().expect("an object").clone();
        let good = arguments(json!({ "columns": ["Home", "Late"], "rows": [["A-101", 3]] }));
        let shown = table(&good).expect("a table");
        assert_eq!(shown.rows, [["A-101", "3"]]);
        for bad in [
            json!({}),
            json!({ "columns": ["Home"], "rows": [] }),
            json!({ "columns": ["Home"], "rows": [["A-101", "3"]] }),
            json!({ "columns": ["Home"], "rows": "A-101" }),
        ] {
            assert!(table(&arguments(bad)).is_err());
        }
    }

    #[test]
    fn reads_what_models_leave_out_or_empty() {
        let arguments = json!({ "query": " ", "page": 3, "month": "December" });
        let arguments = arguments.as_object().expect("an object");
        assert_eq!(word(arguments, "query"), None);
        assert_eq!(page(arguments).expect("a page").offset, 200);
        assert!(month(arguments, "month").is_err());
        assert_eq!(month(arguments, "late_since").expect("none"), None);
    }
}
