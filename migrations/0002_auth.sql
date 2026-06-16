-- ============================================================================
-- 0002_auth.sql — households + auth columns (PostgreSQL 16)
--
-- Adds shared "households" (one budget shared by a family) and the auth columns
-- on users. Budget data tables gain a nullable household_id so they can be
-- scoped to a household.
--
-- NOTE: the in-memory store (APP_PERSISTENCE=memory) already implements all of
-- this. Wiring the Postgres store to households is a follow-up; this migration
-- keeps the schema forward-ready.
-- ============================================================================

BEGIN;

-- ---------------------------------------------------------------------------
-- households — one shared budget per family
-- ---------------------------------------------------------------------------
CREATE TABLE IF NOT EXISTS households (
    id          UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    name        TEXT NOT NULL,
    owner_id    UUID,                         -- FK added after users.household_id exists
    invite_code TEXT UNIQUE,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now()
);

-- ---------------------------------------------------------------------------
-- users — auth + household membership
-- ---------------------------------------------------------------------------
ALTER TABLE users ADD COLUMN IF NOT EXISTS password_hash TEXT;
ALTER TABLE users ADD COLUMN IF NOT EXISTS household_id UUID REFERENCES households(id) ON DELETE CASCADE;
ALTER TABLE users ADD COLUMN IF NOT EXISTS role TEXT NOT NULL DEFAULT 'member'
    CHECK (role IN ('owner', 'member'));

CREATE INDEX IF NOT EXISTS idx_users_household ON users(household_id);

-- households.owner_id references a user
ALTER TABLE households
    DROP CONSTRAINT IF EXISTS households_owner_fk,
    ADD CONSTRAINT households_owner_fk FOREIGN KEY (owner_id) REFERENCES users(id) ON DELETE SET NULL;

-- ---------------------------------------------------------------------------
-- Scope budget data to a household (nullable for forward-compatibility)
-- ---------------------------------------------------------------------------
ALTER TABLE accounts     ADD COLUMN IF NOT EXISTS household_id UUID REFERENCES households(id) ON DELETE CASCADE;
ALTER TABLE categories   ADD COLUMN IF NOT EXISTS household_id UUID REFERENCES households(id) ON DELETE CASCADE;
ALTER TABLE receipts     ADD COLUMN IF NOT EXISTS household_id UUID REFERENCES households(id) ON DELETE CASCADE;
ALTER TABLE transactions ADD COLUMN IF NOT EXISTS household_id UUID REFERENCES households(id) ON DELETE CASCADE;

CREATE INDEX IF NOT EXISTS idx_categories_household ON categories(household_id);
CREATE INDEX IF NOT EXISTS idx_receipts_household ON receipts(household_id);
CREATE INDEX IF NOT EXISTS idx_transactions_household ON transactions(household_id);

COMMIT;
