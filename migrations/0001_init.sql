-- ============================================================================
-- 0001_init.sql — initial schema (PostgreSQL 16)
-- Per design doc "5. Data Model":
--   users / accounts / categories / budgets / receipts / transactions / line_items
-- Normalizes line_items as the core of splitting so budget impact can be recomputed per line.
-- ============================================================================

BEGIN;

-- For UUID generation (gen_random_uuid)
CREATE EXTENSION IF NOT EXISTS pgcrypto;

-- ---------------------------------------------------------------------------
-- users — users
-- ---------------------------------------------------------------------------
CREATE TABLE IF NOT EXISTS users (
    id           UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    email        TEXT NOT NULL UNIQUE,
    display_name TEXT,
    created_at   TIMESTAMPTZ NOT NULL DEFAULT now()
);

-- ---------------------------------------------------------------------------
-- accounts — accounts (bank / card / manual)
-- ---------------------------------------------------------------------------
CREATE TABLE IF NOT EXISTS accounts (
    id         UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id    UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    provider   TEXT NOT NULL DEFAULT 'manual'
                 CHECK (provider IN ('plaid', 'mx', 'manual')),
    name       TEXT,
    currency   CHAR(3) NOT NULL DEFAULT 'USD',
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX IF NOT EXISTS idx_accounts_user ON accounts(user_id);

-- ---------------------------------------------------------------------------
-- categories — budget categories (collapsible group unit)
-- ---------------------------------------------------------------------------
CREATE TABLE IF NOT EXISTS categories (
    id         UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id    UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    group_name TEXT,
    name       TEXT NOT NULL,
    sort_order INT NOT NULL DEFAULT 0
);
CREATE INDEX IF NOT EXISTS idx_categories_user ON categories(user_id);
CREATE UNIQUE INDEX IF NOT EXISTS uq_categories_user_name ON categories(user_id, name);

-- ---------------------------------------------------------------------------
-- budgets — monthly budget (category x month)
-- ---------------------------------------------------------------------------
CREATE TABLE IF NOT EXISTS budgets (
    id          UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    category_id UUID NOT NULL REFERENCES categories(id) ON DELETE CASCADE,
    month       DATE NOT NULL,            -- target month (first day of month)
    budgeted    NUMERIC(12,2) NOT NULL DEFAULT 0,
    UNIQUE (category_id, month)
);
CREATE INDEX IF NOT EXISTS idx_budgets_month ON budgets(month);

-- ---------------------------------------------------------------------------
-- receipts — receipts
-- ---------------------------------------------------------------------------
CREATE TABLE IF NOT EXISTS receipts (
    id         UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id    UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    image_key  TEXT,                       -- Object Storage key
    merchant   TEXT,
    total      NUMERIC(12,2),
    status     TEXT NOT NULL DEFAULT 'uploaded'
                 CHECK (status IN ('uploaded', 'parsing', 'reviewed', 'committed')),
    parsed_at  TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX IF NOT EXISTS idx_receipts_user ON receipts(user_id);

-- ---------------------------------------------------------------------------
-- transactions — transactions
-- ---------------------------------------------------------------------------
CREATE TABLE IF NOT EXISTS transactions (
    id          UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id     UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    account_id  UUID REFERENCES accounts(id) ON DELETE SET NULL,
    receipt_id  UUID REFERENCES receipts(id) ON DELETE SET NULL,   -- source receipt (optional)
    occurred_on DATE NOT NULL,
    amount      NUMERIC(12,2) NOT NULL,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX IF NOT EXISTS idx_transactions_user ON transactions(user_id);
CREATE INDEX IF NOT EXISTS idx_transactions_occurred ON transactions(occurred_on);
CREATE INDEX IF NOT EXISTS idx_transactions_receipt ON transactions(receipt_id);

-- ---------------------------------------------------------------------------
-- line_items — line items (per-row, the core of splitting)
-- ---------------------------------------------------------------------------
CREATE TABLE IF NOT EXISTS line_items (
    id             UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    transaction_id UUID NOT NULL REFERENCES transactions(id) ON DELETE CASCADE,
    category_id    UUID REFERENCES categories(id) ON DELETE SET NULL,
    raw_name       TEXT,                    -- raw receipt name (e.g. KS ORG EVOO)
    amount         NUMERIC(12,2) NOT NULL,
    ai_confidence  NUMERIC(4,3),            -- AI confidence (0.000-1.000)
    assigned_by    TEXT NOT NULL DEFAULT 'ai'
                     CHECK (assigned_by IN ('ai', 'user'))
);
CREATE INDEX IF NOT EXISTS idx_line_items_tx ON line_items(transaction_id);
CREATE INDEX IF NOT EXISTS idx_line_items_category ON line_items(category_id);

COMMIT;
