pub const MIGRATION_001_NAME: &str = "001_initial_schema";

pub const MIGRATION_001_SQL: &str = r#"
CREATE TABLE IF NOT EXISTS users (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    username TEXT NOT NULL UNIQUE,
    password_hash TEXT NOT NULL,
    full_name TEXT NOT NULL,
    role TEXT NOT NULL DEFAULT 'operator',
    is_active INTEGER NOT NULL DEFAULT 1,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS opd_settings (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    opd_name TEXT NOT NULL,
    opd_short_name TEXT NOT NULL DEFAULT 'BKAD',
    address TEXT NOT NULL DEFAULT '',
    city TEXT NOT NULL DEFAULT '',
    phone TEXT NOT NULL DEFAULT '',
    email TEXT NOT NULL DEFAULT '',
    logo_path TEXT,
    signer_name TEXT NOT NULL DEFAULT '',
    signer_nip TEXT NOT NULL DEFAULT '',
    signer_title TEXT NOT NULL DEFAULT 'Kepala Badan Keuangan dan Aset Daerah',
    updated_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS departments (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    name TEXT NOT NULL UNIQUE,
    description TEXT NOT NULL DEFAULT '',
    is_active INTEGER NOT NULL DEFAULT 1,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS employees (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    nip TEXT UNIQUE,
    name TEXT NOT NULL,
    position TEXT NOT NULL DEFAULT '',
    rank TEXT NOT NULL DEFAULT '',
    grade TEXT NOT NULL DEFAULT '',
    department_id INTEGER REFERENCES departments(id) ON DELETE SET NULL,
    is_active INTEGER NOT NULL DEFAULT 1,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_employees_name ON employees(name);
CREATE INDEX IF NOT EXISTS idx_employees_department ON employees(department_id);
CREATE INDEX IF NOT EXISTS idx_employees_active ON employees(is_active);

CREATE TABLE IF NOT EXISTS official_trips (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    assignment_number TEXT NOT NULL UNIQUE,
    assignment_date TEXT NOT NULL,
    trip_type TEXT NOT NULL CHECK (trip_type IN ('dalam_daerah', 'luar_daerah')),
    destination TEXT NOT NULL,
    purpose TEXT NOT NULL,
    departure_date TEXT NOT NULL,
    return_date TEXT NOT NULL,
    duration_days INTEGER NOT NULL CHECK (duration_days >= 1),
    notes TEXT NOT NULL DEFAULT '',
    created_by INTEGER REFERENCES users(id) ON DELETE SET NULL,
    deleted_at TEXT,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    CHECK (return_date >= departure_date)
);

CREATE INDEX IF NOT EXISTS idx_trips_departure ON official_trips(departure_date);
CREATE INDEX IF NOT EXISTS idx_trips_type ON official_trips(trip_type);
CREATE INDEX IF NOT EXISTS idx_trips_deleted ON official_trips(deleted_at);

CREATE TABLE IF NOT EXISTS trip_participants (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    official_trip_id INTEGER NOT NULL REFERENCES official_trips(id) ON DELETE CASCADE,
    employee_id INTEGER NOT NULL REFERENCES employees(id) ON DELETE RESTRICT,
    created_at TEXT NOT NULL,
    UNIQUE(official_trip_id, employee_id)
);

CREATE INDEX IF NOT EXISTS idx_participants_trip ON trip_participants(official_trip_id);
CREATE INDEX IF NOT EXISTS idx_participants_employee ON trip_participants(employee_id);

CREATE TABLE IF NOT EXISTS activity_logs (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    user_id INTEGER REFERENCES users(id) ON DELETE SET NULL,
    action TEXT NOT NULL,
    entity_type TEXT NOT NULL,
    entity_id INTEGER,
    description TEXT NOT NULL,
    created_at TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_activity_created ON activity_logs(created_at DESC);
"#;

pub const MIGRATION_002_NAME: &str = "002_bpk_lampiran_fields";

pub const MIGRATION_002_SQL: &str = r#"
ALTER TABLE employees ADD COLUMN name_no_title TEXT NOT NULL DEFAULT '';

ALTER TABLE official_trips ADD COLUMN destination_institution TEXT NOT NULL DEFAULT '';

ALTER TABLE opd_settings ADD COLUMN lra_luar_daerah INTEGER NOT NULL DEFAULT 0;
ALTER TABLE opd_settings ADD COLUMN lra_dalam_daerah INTEGER NOT NULL DEFAULT 0;

ALTER TABLE trip_participants ADD COLUMN sppd_number TEXT NOT NULL DEFAULT '';
ALTER TABLE trip_participants ADD COLUMN sppd_date TEXT NOT NULL DEFAULT '';
ALTER TABLE trip_participants ADD COLUMN tbk_number TEXT NOT NULL DEFAULT '';
ALTER TABLE trip_participants ADD COLUMN tbk_date TEXT NOT NULL DEFAULT '';
ALTER TABLE trip_participants ADD COLUMN daily_allowance_per_day INTEGER NOT NULL DEFAULT 0;
ALTER TABLE trip_participants ADD COLUMN daily_allowance INTEGER NOT NULL DEFAULT 0;
ALTER TABLE trip_participants ADD COLUMN ticket_transport_cost INTEGER NOT NULL DEFAULT 0;
ALTER TABLE trip_participants ADD COLUMN taxi_cost INTEGER NOT NULL DEFAULT 0;
ALTER TABLE trip_participants ADD COLUMN lodging_cost INTEGER NOT NULL DEFAULT 0;
ALTER TABLE trip_participants ADD COLUMN representation_cost INTEGER NOT NULL DEFAULT 0;
ALTER TABLE trip_participants ADD COLUMN vehicle_rental_cost INTEGER NOT NULL DEFAULT 0;
ALTER TABLE trip_participants ADD COLUMN other_cost INTEGER NOT NULL DEFAULT 0;
ALTER TABLE trip_participants ADD COLUMN total_paid INTEGER NOT NULL DEFAULT 0;
ALTER TABLE trip_participants ADD COLUMN hotel_name TEXT NOT NULL DEFAULT '';
ALTER TABLE trip_participants ADD COLUMN hotel_bill_number TEXT NOT NULL DEFAULT '';
ALTER TABLE trip_participants ADD COLUMN hotel_room_number TEXT NOT NULL DEFAULT '';
ALTER TABLE trip_participants ADD COLUMN hotel_checkin_date TEXT NOT NULL DEFAULT '';
ALTER TABLE trip_participants ADD COLUMN hotel_checkout_date TEXT NOT NULL DEFAULT '';
ALTER TABLE trip_participants ADD COLUMN dep_carrier TEXT NOT NULL DEFAULT '';
ALTER TABLE trip_participants ADD COLUMN dep_ticket_number TEXT NOT NULL DEFAULT '';
ALTER TABLE trip_participants ADD COLUMN dep_flight_number TEXT NOT NULL DEFAULT '';
ALTER TABLE trip_participants ADD COLUMN dep_time TEXT NOT NULL DEFAULT '';
ALTER TABLE trip_participants ADD COLUMN dep_seat_number TEXT NOT NULL DEFAULT '';
ALTER TABLE trip_participants ADD COLUMN dep_date TEXT NOT NULL DEFAULT '';
ALTER TABLE trip_participants ADD COLUMN dep_origin TEXT NOT NULL DEFAULT '';
ALTER TABLE trip_participants ADD COLUMN dep_destination TEXT NOT NULL DEFAULT '';
ALTER TABLE trip_participants ADD COLUMN dep_price INTEGER NOT NULL DEFAULT 0;
ALTER TABLE trip_participants ADD COLUMN ret_carrier TEXT NOT NULL DEFAULT '';
ALTER TABLE trip_participants ADD COLUMN ret_ticket_number TEXT NOT NULL DEFAULT '';
ALTER TABLE trip_participants ADD COLUMN ret_flight_number TEXT NOT NULL DEFAULT '';
ALTER TABLE trip_participants ADD COLUMN ret_time TEXT NOT NULL DEFAULT '';
ALTER TABLE trip_participants ADD COLUMN ret_seat_number TEXT NOT NULL DEFAULT '';
ALTER TABLE trip_participants ADD COLUMN ret_date TEXT NOT NULL DEFAULT '';
ALTER TABLE trip_participants ADD COLUMN ret_origin TEXT NOT NULL DEFAULT '';
ALTER TABLE trip_participants ADD COLUMN ret_destination TEXT NOT NULL DEFAULT '';
ALTER TABLE trip_participants ADD COLUMN ret_price INTEGER NOT NULL DEFAULT 0;
"#;

pub const MIGRATION_003_NAME: &str = "003_trip_evidences";

pub const MIGRATION_003_SQL: &str = r#"
CREATE TABLE IF NOT EXISTS trip_evidences (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    official_trip_id INTEGER REFERENCES official_trips(id) ON DELETE SET NULL,
    title TEXT NOT NULL,
    original_file_name TEXT NOT NULL,
    stored_file_name TEXT NOT NULL UNIQUE,
    file_path TEXT NOT NULL,
    file_size_bytes INTEGER NOT NULL CHECK (file_size_bytes > 0 AND file_size_bytes <= 10485760),
    notes TEXT NOT NULL DEFAULT '',
    uploaded_by INTEGER REFERENCES users(id) ON DELETE SET NULL,
    created_at TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_evidences_trip ON trip_evidences(official_trip_id);
CREATE INDEX IF NOT EXISTS idx_evidences_created ON trip_evidences(created_at DESC);
"#;
