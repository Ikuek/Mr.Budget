# Mr. Budget

An AI receipt‑splitting budgeting app with **shared family budgets**. Upload one
receipt photo and each line item is split into the right budget category — so a
single Costco trip lands across *Groceries / Household / Electronics / Pharmacy*
instead of one lump. The home screen makes spend **magnitude** visible (a $2,150
rent envelope visually dwarfs a $45 coffee budget; overspending bleeds past its
bounds).

Built as a monorepo: a type‑safe **Rust/WASM** frontend (Leptos) and an async
**Python/FastAPI** backend, with multi‑user auth and households (one budget shared
by a family).

| Part | Tech | Role |
| --- | --- | --- |
| `frontend/` | Rust + [Leptos](https://leptos.dev/) (CSR/WASM), Inter, design tokens | UI (SPA) |
| `backend/` | Python 3.12 + [FastAPI](https://fastapi.tiangolo.com/) | REST + SSE API |

## Highlights

- **Three "impact" visualizations** of budget vs. spend, switchable live:
  **Magnitude bars** (length ∝ budget, fill ∝ spent, red bleed = overspend),
  **Spending map** (treemap by spend), **Envelope rings** (radial gauges) — plus
  a YNAB‑style **Register** and a **Reports** view. Light / dark with a toggle.
- **Inline budget editing**: click a category's budget → edit → Enter / focus‑out to save.
- **AI receipt split**: upload → parse (SSE progress) → review & correct categories
  (confidence‑flagged rows, live subtotals) → commit. Parsing runs against an
  **offline deterministic stub** by default (no API key needed); set
  `ANTHROPIC_API_KEY` to swap in Claude Vision.
- **Shared family budgets**: register to create a household (you're the owner);
  family members join with an **invite code** and share one budget. Owner‑only
  member management. Password auth (PBKDF2), token sessions, every endpoint
  household‑scoped.

## Getting started (local, no Docker/DB needed)

Two processes — the default **memory mode** persists to a local JSON file, so
accounts and the budget survive restarts.

```sh
# 1) Backend  (terminal A)
cd backend
uv sync                                            # install deps (first time)
uv run uvicorn app.main:app --reload --port 3000   # http://127.0.0.1:3000  (docs: /docs)

# 2) Frontend (terminal B)
cd frontend
trunk serve                                        # http://127.0.0.1:8080
```

Then open http://127.0.0.1:8080 → **Create account** (the first user owns a new
family) → **Settings** → share the **invite code** → family members register with
that code to share the same budget.

### Required tools

| Tool | Purpose | Install |
| --- | --- | --- |
| Rust (rustup) + `wasm32-unknown-unknown` | build | https://rustup.rs/ · `rustup target add wasm32-unknown-unknown` |
| trunk | WASM bundler / dev server | `cargo install trunk` |
| uv | Python deps | https://docs.astral.sh/uv/ |

Inter is loaded from Google Fonts (system‑font fallback offline).

## API (overview)

`POST /api/auth/register · /login · /logout` · `GET /api/auth/me` ·
`GET /api/household` · `POST /api/household/invite:rotate` · `DELETE /api/household/members/{id}` ·
`GET /api/budget` · `PATCH /api/categories/{id}/budget` ·
`POST /api/receipts:presign · /{id}:parse` · `GET /{id}/events` (SSE) · `GET /{id}/line-items` ·
`PATCH /api/line-items/{id}` · `POST /api/receipts/{id}:commit` ·
`GET /api/transactions` · `GET /api/reports/spending`.

All `/api/*` (except the SSE progress relay) require `Authorization: Bearer <token>`
and are scoped to the caller's household. Full contract: `shared/openapi.yaml`.

## Persistence & infra

- **Memory mode** (default): in‑memory store + JSON file (`backend/.localdata.json`,
  gitignored). No Docker/DB required.
- **PostgreSQL**: schema is provided (`migrations/0001_init.sql`, `0002_auth.sql`)
  plus SQLAlchemy ORM. `infra/docker-compose.yml` brings up Postgres / Redis /
  MinIO. *(Wiring the Postgres store to households is a follow‑up; memory mode is
  fully functional.)*

## Testing

```sh
cd backend  && uv run pytest -q          # auth, household sharing, receipt flow
cd frontend && cargo test                # in-file unit tests (formatting, calc, subtotals)
```

`.github/workflows/ci.yml` runs Rust (fmt / clippy / test / build) and Python
(pytest) on push. E2E (Playwright) lives in `frontend/end2end/`.

## Structure

```
frontend/   Leptos CSR app  (src/{api,components,models,pages,services,state,views}, styles/, tests/, end2end/)
backend/    FastAPI app      (app/{api,services,models,schemas,db,workers,security}, tests/{unit,integration})
shared/     openapi.yaml + categories.json
migrations/ PostgreSQL schema (0001 init, 0002 auth/households)
infra/      docker-compose (PG/Redis/MinIO) + k8s placeholder
.github/    CI/CD workflows
```

## Notes

This is a portfolio / self‑hosted project. Auth is real (hashing, token sessions,
endpoint protection, per‑household isolation) but **not production‑hardened**:
tokens live in `localStorage`, there's no token expiry/refresh, HTTPS, CSRF, rate
limiting, or email verification. Receipt parsing and bank linking (Plaid/MX) ship
as interfaces with offline stubs.
