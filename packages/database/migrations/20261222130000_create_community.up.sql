-- The community: homes, bills, amenities, tickets, the gate, neighbors and notifications.
-- Accounts are rsauth's (`auth.users`).

CREATE TABLE households (
  created_at  timestamptz NOT NULL,
  archived_at timestamptz,
  area        integer     NOT NULL CHECK (area > 0),
  id          uuid        PRIMARY KEY,
  label       text        NOT NULL
);
CREATE UNIQUE INDEX households_label_idx ON households (lower(label));

CREATE TABLE household_members (
  since        timestamptz NOT NULL,
  household_id uuid        NOT NULL REFERENCES households (id) ON DELETE CASCADE,
  user_id      uuid        NOT NULL REFERENCES auth.users (id) ON DELETE CASCADE,
  -- An owner who lives elsewhere, for example because the home is let.
  absent       boolean     NOT NULL,
  relation     text        NOT NULL CHECK (relation IN ('owner', 'tenant', 'family')),
  PRIMARY KEY (household_id, user_id),
  CHECK (NOT absent OR relation = 'owner')
);
CREATE INDEX household_members_user_id_idx ON household_members (user_id);

-- People with a job besides living here. Administrators and gate staff have theirs from rsauth.
CREATE TABLE duties (
  since   timestamptz NOT NULL,
  user_id uuid        PRIMARY KEY REFERENCES auth.users (id) ON DELETE CASCADE,
  duty    text        NOT NULL CHECK (duty IN ('committee', 'maintenance'))
);

-- The price of a square foot, in minor units, from `month` until the next row.
CREATE TABLE maintenance_rates (
  price    integer NOT NULL CHECK (price > 0),
  month    date    PRIMARY KEY CHECK (extract(day FROM month) = 1),
  currency text    NOT NULL CHECK (currency ~ '^[A-Z]{3}$')
);

-- When bills are due. No row means the defaults.
CREATE TABLE billing_terms (
  late_fee      bigint  NOT NULL CHECK (late_fee >= 0),
  due_day       integer NOT NULL CHECK (due_day BETWEEN 1 AND 28),
  reminder_days integer NOT NULL CHECK (reminder_days BETWEEN 0 AND 14),
  singleton     boolean PRIMARY KEY DEFAULT true CHECK (singleton)
);

-- What every new bill has on top of the maintenance, in minor units.
CREATE TABLE extra_charges (
  price integer NOT NULL CHECK (price > 0),
  id    uuid    PRIMARY KEY,
  name  text    NOT NULL,
  basis text    NOT NULL CHECK (basis IN ('home', 'area'))
);

CREATE TABLE bills (
  issued_at      timestamptz NOT NULL,
  voided_at      timestamptz,
  paid_at        timestamptz,
  reminded_at    timestamptz,
  amount         bigint      NOT NULL CHECK (amount >= area::bigint * price),
  -- Owed on top once the due date has passed.
  late_fee       bigint      NOT NULL CHECK (late_fee >= 0),
  paid_fee       bigint      CHECK (paid_fee IN (0, late_fee)),
  month          date        NOT NULL CHECK (extract(day FROM month) = 1),
  due_on         date        NOT NULL,
  paid_on        date,
  area           integer     NOT NULL,
  price          integer     NOT NULL,
  id             uuid        PRIMARY KEY,
  household_id   uuid        NOT NULL REFERENCES households (id),
  currency       text        NOT NULL,
  void_reason    text,
  payment_method text        CHECK (payment_method IN ('upi', 'bank', 'cash', 'cheque', 'other')),
  -- The extra charges as they were when the bill was issued.
  charge_names   text[]      NOT NULL,
  charge_amounts bigint[]    NOT NULL,
  CHECK (cardinality(charge_names) = cardinality(charge_amounts)),
  CHECK ((voided_at IS NULL) = (void_reason IS NULL)),
  CHECK ((paid_at IS NULL) = (paid_on IS NULL)),
  CHECK ((paid_at IS NULL) = (paid_fee IS NULL)),
  CHECK ((paid_at IS NULL) = (payment_method IS NULL)),
  CHECK (paid_at IS NULL OR voided_at IS NULL)
);
-- One standing bill a month for each household.
CREATE UNIQUE INDEX bills_standing_idx ON bills (household_id, month) WHERE voided_at IS NULL;
CREATE INDEX bills_household_id_idx ON bills (household_id, month);
CREATE INDEX bills_month_idx ON bills (month);
CREATE INDEX bills_unpaid_idx ON bills (due_on) WHERE paid_at IS NULL AND voided_at IS NULL;

CREATE TABLE amenities (
  created_at  timestamptz NOT NULL,
  archived_at timestamptz,
  id          uuid        PRIMARY KEY,
  name        text        NOT NULL,
  description text
);

CREATE TABLE amenity_slots (
  starts_at    timestamptz NOT NULL,
  ends_at      timestamptz NOT NULL,
  withdrawn_at timestamptz,
  capacity     integer     NOT NULL CHECK (capacity > 0),
  id           uuid        PRIMARY KEY,
  amenity_id   uuid        NOT NULL REFERENCES amenities (id),
  CHECK (ends_at > starts_at)
);
CREATE INDEX amenity_slots_time_idx ON amenity_slots (amenity_id, starts_at)
  WHERE withdrawn_at IS NULL;

CREATE TABLE reservations (
  created_at   timestamptz NOT NULL,
  cancelled_at timestamptz,
  id           uuid        PRIMARY KEY,
  slot_id      uuid        NOT NULL REFERENCES amenity_slots (id),
  household_id uuid        NOT NULL REFERENCES households (id)
);
CREATE UNIQUE INDEX reservations_standing_idx ON reservations (slot_id, household_id)
  WHERE cancelled_at IS NULL;
CREATE INDEX reservations_household_id_idx ON reservations (household_id);

CREATE TABLE tickets (
  created_at   timestamptz NOT NULL,
  updated_at   timestamptz NOT NULL,
  id           uuid        PRIMARY KEY,
  household_id uuid        NOT NULL REFERENCES households (id),
  author_id    uuid        NOT NULL REFERENCES auth.users (id) ON DELETE CASCADE,
  assignee_id  uuid        REFERENCES auth.users (id) ON DELETE SET NULL,
  urgent       boolean     NOT NULL,
  title        text        NOT NULL,
  body         text        NOT NULL,
  category     text        NOT NULL CHECK (category IN (
    'plumbing', 'electrical', 'lifts', 'amenities', 'cleaning', 'security', 'other'
  )),
  status       text        NOT NULL
    CHECK (status IN ('open', 'in_progress', 'waiting', 'resolved', 'closed'))
);
CREATE INDEX tickets_updated_at_idx ON tickets (updated_at);
CREATE INDEX tickets_author_id_idx ON tickets (author_id, updated_at);
CREATE INDEX tickets_assignee_id_idx ON tickets (assignee_id, updated_at);

CREATE TABLE ticket_updates (
  created_at    timestamptz NOT NULL,
  id            uuid        PRIMARY KEY,
  ticket_id     uuid        NOT NULL REFERENCES tickets (id) ON DELETE CASCADE,
  author_id     uuid        REFERENCES auth.users (id) ON DELETE SET NULL,
  assignee_id   uuid        REFERENCES auth.users (id) ON DELETE SET NULL,
  help_desk     boolean     NOT NULL,
  -- The ticket went to `assignee_id`, or to nobody.
  reassigned    boolean     NOT NULL,
  urgent        boolean,
  status        text
    CHECK (status IN ('open', 'in_progress', 'waiting', 'resolved', 'closed')),
  body          text,
  CHECK (reassigned OR urgent IS NOT NULL OR status IS NOT NULL OR body IS NOT NULL)
);
CREATE INDEX ticket_updates_ticket_id_idx ON ticket_updates (ticket_id, id);
CREATE INDEX ticket_updates_author_id_idx ON ticket_updates (author_id);
CREATE INDEX ticket_updates_assignee_id_idx ON ticket_updates (assignee_id);

CREATE TABLE gates (
  created_at timestamptz NOT NULL,
  closed_at  timestamptz,
  id         uuid        PRIMARY KEY,
  name       text        NOT NULL
);
CREATE UNIQUE INDEX gates_name_idx ON gates (lower(name));

-- One row at most. No row means the defaults.
CREATE TABLE gate_rules (
  call_after        integer NOT NULL CHECK (call_after > 0),
  singleton         boolean PRIMARY KEY DEFAULT true CHECK (singleton),
  ask_absent_owners boolean NOT NULL,
  leave_at_gate     boolean NOT NULL
);

CREATE TABLE watch_list (
  created_at timestamptz NOT NULL,
  id         uuid        PRIMARY KEY,
  added_by   uuid        REFERENCES auth.users (id) ON DELETE SET NULL,
  name       text        NOT NULL,
  phone      text,
  reason     text        NOT NULL
);
CREATE INDEX watch_list_added_by_idx ON watch_list (added_by);

CREATE TABLE passes (
  valid_from   timestamptz NOT NULL,
  valid_until  timestamptz NOT NULL,
  created_at   timestamptz NOT NULL,
  revoked_at   timestamptz,
  -- The first visit. A pass without days lets one visit in.
  used_at      timestamptz,
  from_time    time,
  to_time      time,
  people       integer     NOT NULL CHECK (people > 0),
  id           uuid        PRIMARY KEY,
  household_id uuid        NOT NULL REFERENCES households (id),
  created_by   uuid        REFERENCES auth.users (id) ON DELETE SET NULL,
  kind         text        NOT NULL CHECK (kind IN ('guest', 'delivery', 'cab', 'help')),
  visitor_name text        NOT NULL,
  vehicle      text,
  code         text        NOT NULL UNIQUE,
  -- ISO weekdays, 1 is Monday. Set together with the times for a recurring pass.
  days         smallint[],
  CHECK (valid_until > valid_from),
  CHECK ((days IS NULL) = (from_time IS NULL) AND (days IS NULL) = (to_time IS NULL))
);
CREATE INDEX passes_household_id_idx ON passes (household_id, id);
CREATE INDEX passes_created_by_idx ON passes (created_by);
CREATE INDEX passes_valid_until_idx ON passes (valid_until);

CREATE TABLE visitor_requests (
  created_at   timestamptz NOT NULL,
  decided_at   timestamptz,
  admitted_at  timestamptz,
  -- When the gate last asked again.
  rung_at      timestamptz,
  id           uuid        PRIMARY KEY,
  household_id uuid        NOT NULL REFERENCES households (id),
  gate_id      uuid        REFERENCES gates (id),
  decided_by   uuid        REFERENCES auth.users (id) ON DELETE SET NULL,
  kind         text        NOT NULL CHECK (kind IN ('guest', 'delivery', 'cab', 'help')),
  visitor_name text        NOT NULL,
  phone        text,
  note         text,
  answer       text        CHECK (answer IN ('let_in', 'leave_at_gate', 'deny')),
  -- What `decided_by` was to the home when they answered.
  answered_as  text        CHECK (answered_as IN ('owner', 'tenant', 'family')),
  CHECK ((answer IS NULL) = (decided_at IS NULL) AND (answer IS NULL) = (answered_as IS NULL)),
  CHECK (admitted_at IS NULL OR answer IS NOT DISTINCT FROM 'let_in')
);
CREATE INDEX visitor_requests_household_id_idx ON visitor_requests (household_id, id);
CREATE INDEX visitor_requests_created_at_idx ON visitor_requests (created_at);
CREATE INDEX visitor_requests_decided_by_idx ON visitor_requests (decided_by);
CREATE INDEX visitor_requests_gate_id_idx ON visitor_requests (gate_id);

CREATE TABLE visitor_photos (
  request_id uuid  PRIMARY KEY REFERENCES visitor_requests (id) ON DELETE CASCADE,
  kind       text  NOT NULL CHECK (kind IN ('image/jpeg', 'image/png', 'image/webp')),
  bytes      bytea NOT NULL
);
-- Photos are compressed already.
ALTER TABLE visitor_photos ALTER COLUMN bytes SET STORAGE EXTERNAL;

CREATE TABLE visits (
  entered_at   timestamptz NOT NULL,
  left_at      timestamptz,
  people       integer     NOT NULL CHECK (people > 0),
  id           uuid        PRIMARY KEY,
  household_id uuid        NOT NULL REFERENCES households (id),
  gate_id      uuid        REFERENCES gates (id),
  pass_id      uuid        REFERENCES passes (id) ON DELETE SET NULL,
  request_id   uuid        UNIQUE REFERENCES visitor_requests (id) ON DELETE SET NULL,
  admitted_by  uuid        REFERENCES auth.users (id) ON DELETE SET NULL,
  kind         text        NOT NULL CHECK (kind IN ('guest', 'delivery', 'cab', 'help')),
  visitor_name text        NOT NULL
);
CREATE INDEX visits_household_id_idx ON visits (household_id, id);
CREATE INDEX visits_entered_at_idx ON visits (entered_at);
CREATE INDEX visits_pass_id_idx ON visits (pass_id);
CREATE INDEX visits_admitted_by_idx ON visits (admitted_by);
CREATE INDEX visits_gate_id_idx ON visits (gate_id);

-- No row means the defaults.
CREATE TABLE contact_settings (
  user_id       uuid    PRIMARY KEY REFERENCES auth.users (id) ON DELETE CASCADE,
  messages      boolean NOT NULL DEFAULT true,
  calls         boolean NOT NULL DEFAULT false,
  announcements boolean NOT NULL DEFAULT true,
  tickets       boolean NOT NULL DEFAULT true,
  phone         text
);

CREATE TABLE neighbor_ties (
  created_at timestamptz NOT NULL,
  user_id    uuid        NOT NULL REFERENCES auth.users (id) ON DELETE CASCADE,
  other_id   uuid        NOT NULL REFERENCES auth.users (id) ON DELETE CASCADE,
  kind       text        NOT NULL CHECK (kind IN ('block', 'follow')),
  PRIMARY KEY (user_id, other_id, kind),
  CHECK (user_id <> other_id)
);
CREATE INDEX neighbor_ties_other_id_idx ON neighbor_ties (other_id, kind);

-- Encrypted on the sender's device, under the key of a group of the two people.
CREATE TABLE messages (
  created_at   timestamptz NOT NULL,
  read_at      timestamptz,
  id           uuid        PRIMARY KEY,
  sender_id    uuid        NOT NULL REFERENCES auth.users (id) ON DELETE CASCADE,
  recipient_id uuid        NOT NULL REFERENCES auth.users (id) ON DELETE CASCADE,
  group_id     uuid        NOT NULL,
  kid          text        NOT NULL,
  sealed       text        NOT NULL
);
CREATE INDEX messages_sender_id_idx ON messages (sender_id, recipient_id, created_at, id);
CREATE INDEX messages_recipient_id_idx ON messages (recipient_id, sender_id, created_at, id);

CREATE TABLE posts (
  created_at   timestamptz NOT NULL,
  id           uuid        PRIMARY KEY,
  author_id    uuid        REFERENCES auth.users (id) ON DELETE SET NULL,
  announcement boolean     NOT NULL,
  title        text        NOT NULL,
  body         text        NOT NULL
);
CREATE INDEX posts_author_id_idx ON posts (author_id);

CREATE TABLE notifications (
  created_at timestamptz NOT NULL,
  read_at    timestamptz,
  -- When it was handed to the push services.
  pushed_at  timestamptz,
  id         uuid        PRIMARY KEY,
  user_id    uuid        NOT NULL REFERENCES auth.users (id) ON DELETE CASCADE,
  subject_id uuid        NOT NULL,
  kind       text        NOT NULL CHECK (kind IN (
    'announcement', 'post', 'visitor_request', 'ticket', 'bill', 'bill_reminder',
    'reservation_cancelled'
  ))
);
CREATE INDEX notifications_user_id_idx ON notifications (user_id, id);
CREATE INDEX notifications_subject_id_idx ON notifications (subject_id);
CREATE INDEX notifications_created_at_idx ON notifications (created_at);

-- Devices that are told while the app is closed (Web Push), until their session ends.
CREATE TABLE push_subscriptions (
  registered_at timestamptz NOT NULL,
  id            uuid        PRIMARY KEY,
  user_id       uuid        NOT NULL REFERENCES auth.users (id) ON DELETE CASCADE,
  session_id    uuid        NOT NULL REFERENCES auth.sessions (id) ON DELETE CASCADE,
  endpoint      text        NOT NULL UNIQUE,
  public_key    bytea       NOT NULL CHECK (octet_length(public_key) = 65),
  secret        bytea       NOT NULL CHECK (octet_length(secret) = 16)
);
CREATE INDEX push_subscriptions_user_id_idx ON push_subscriptions (user_id, registered_at);
CREATE INDEX push_subscriptions_session_id_idx ON push_subscriptions (session_id);
