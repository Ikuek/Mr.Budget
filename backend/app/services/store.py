"""Persistence layer (Store).

Multi-user with shared **households**: a household is one shared budget that a
family edits together. Users join a household via the owner's invite code.
All budget data (categories/budgets/receipts/transactions) is scoped to a
household_id.

This module implements the in-memory store with JSON file persistence so the
app runs locally (no Docker/DB) and survives restarts. Postgres-mode auth is a
follow-up; `get_store()` raises if APP_PERSISTENCE=postgres.
"""

from __future__ import annotations

import datetime as dt
import json
import os
from functools import lru_cache
from uuid import uuid4

from app.config import get_settings
from app.schemas.account import Account
from app.schemas.auth import AuthResponse, HouseholdOut, Member, UserOut
from app.schemas.budget import Budget, Category, SpendingReport
from app.schemas.receipt import CommitResult, LineItem, LineItemPatch, PresignResponse, Receipt
from app.schemas.transaction import Transaction
from app.security import hash_password, new_invite_code, new_token, verify_password
from app.seed import seeded_categories
from app.services import budget_engine, object_storage
from app.services.budget_engine import CategoryDef

DEFAULT_MONTH = "June 2026"


class AuthError(Exception):
    """Raised for register/login problems; the API maps it to 400/401."""


def _uid() -> str:
    return uuid4().hex


class InMemoryStore:
    def __init__(self) -> None:
        self.settings = get_settings()
        # data shape persisted to JSON
        self._data: dict = {
            "users": {},        # user_id -> user dict
            "households": {},   # household_id -> household dict
            "tokens": {},       # token -> user_id
            "budgets": {},      # household_id -> budget dict
        }
        self._email_index: dict[str, str] = {}  # email(lower) -> user_id (rebuilt, not persisted)
        self._load()

    # ---- persistence ----
    def _load(self) -> None:
        path = self.settings.data_file
        if path and os.path.exists(path):
            try:
                self._data = json.load(open(path, encoding="utf-8"))
                for key in ("users", "households", "tokens", "budgets"):
                    self._data.setdefault(key, {})
            except Exception:  # noqa: BLE001
                pass
        self._reindex()

    def _reindex(self) -> None:
        self._email_index = {u["email"].lower(): uid for uid, u in self._data["users"].items()}

    def _save(self) -> None:
        path = self.settings.data_file
        if not path:
            return
        tmp = f"{path}.tmp"
        with open(tmp, "w", encoding="utf-8") as f:
            json.dump(self._data, f, ensure_ascii=False)
        os.replace(tmp, path)

    # ---- helpers ----
    def _household_budget(self, household_id: str) -> dict:
        return self._data["budgets"][household_id]

    def _seed_budget(self) -> dict:
        cats, budgeted, spent = [], {}, {}
        for sc in seeded_categories():
            cid = _uid()
            cats.append({"id": cid, "group_name": sc.group_name, "name": sc.name, "sort_order": sc.sort_order})
            budgeted[cid] = sc.budgeted
            spent[cid] = 0.0  # a new household starts clean (no fake initial spend)
        return {"categories": cats, "budgeted": budgeted, "spent": spent, "receipts": {}, "transactions": []}

    def _defs(self, household_id: str) -> list[CategoryDef]:
        b = self._household_budget(household_id)
        return [
            CategoryDef(c["id"], c["group_name"], c["name"], c["sort_order"], b["budgeted"].get(c["id"], 0.0))
            for c in b["categories"]
        ]

    def _user_out(self, user: dict) -> UserOut:
        hh = self._data["households"][user["household_id"]]
        return UserOut(
            id=user["id"],
            email=user["email"],
            display_name=user.get("display_name"),
            household_id=user["household_id"],
            household_name=hh["name"],
            role=user["role"],
        )

    # ---- auth ----
    def register(self, email: str, password: str, display_name: str | None, invite_code: str | None) -> AuthResponse:
        email_l = email.strip().lower()
        if email_l in self._email_index:
            raise AuthError("That email is already registered.")

        if invite_code:
            household_id = self._household_id_for_code(invite_code.strip())
            if household_id is None:
                raise AuthError("Invalid invite code.")
            role = "member"
        else:
            # create a new household; this user becomes its owner
            household_id = _uid()
            label = (display_name or email_l.split("@")[0]).strip() or "Family"
            self._data["households"][household_id] = {
                "id": household_id,
                "name": f"{label}'s Budget",
                "owner_id": "",  # filled below
                "invite_code": new_invite_code(),
            }
            self._data["budgets"][household_id] = self._seed_budget()
            role = "owner"

        user_id = _uid()
        user = {
            "id": user_id,
            "email": email,
            "display_name": display_name,
            "password_hash": hash_password(password),
            "household_id": household_id,
            "role": role,
        }
        self._data["users"][user_id] = user
        if role == "owner":
            self._data["households"][household_id]["owner_id"] = user_id
        self._email_index[email_l] = user_id

        token = new_token()
        self._data["tokens"][token] = user_id
        self._save()
        return AuthResponse(token=token, user=self._user_out(user))

    def login(self, email: str, password: str) -> AuthResponse | None:
        uid = self._email_index.get(email.strip().lower())
        if uid is None:
            return None
        user = self._data["users"][uid]
        if not verify_password(password, user["password_hash"]):
            return None
        token = new_token()
        self._data["tokens"][token] = uid
        self._save()
        return AuthResponse(token=token, user=self._user_out(user))

    def logout(self, token: str) -> None:
        if self._data["tokens"].pop(token, None) is not None:
            self._save()

    def user_by_token(self, token: str) -> dict | None:
        uid = self._data["tokens"].get(token)
        return self._data["users"].get(uid) if uid else None

    def me(self, user: dict) -> UserOut:
        return self._user_out(user)

    def _household_id_for_code(self, code: str) -> str | None:
        for hid, hh in self._data["households"].items():
            if hh.get("invite_code") == code:
                return hid
        return None

    # ---- household / members ----
    def household_out(self, household_id: str, requesting_user: dict) -> HouseholdOut:
        hh = self._data["households"][household_id]
        members = [
            Member(id=u["id"], email=u["email"], display_name=u.get("display_name"), role=u["role"])
            for u in self._data["users"].values()
            if u["household_id"] == household_id
        ]
        is_owner = requesting_user["id"] == hh["owner_id"]
        return HouseholdOut(
            id=hh["id"],
            name=hh["name"],
            owner_id=hh["owner_id"],
            members=members,
            invite_code=hh.get("invite_code") if is_owner else None,
        )

    def rotate_invite(self, household_id: str) -> str:
        code = new_invite_code()
        self._data["households"][household_id]["invite_code"] = code
        self._save()
        return code

    def remove_member(self, household_id: str, member_id: str) -> bool:
        hh = self._data["households"][household_id]
        if member_id == hh["owner_id"]:
            return False  # cannot remove the owner
        user = self._data["users"].get(member_id)
        if not user or user["household_id"] != household_id:
            return False
        self._email_index.pop(user["email"].lower(), None)
        del self._data["users"][member_id]
        # drop their sessions
        for tok in [t for t, uid in self._data["tokens"].items() if uid == member_id]:
            del self._data["tokens"][tok]
        self._save()
        return True

    def is_owner(self, household_id: str, user: dict) -> bool:
        return self._data["households"][household_id]["owner_id"] == user["id"]

    # ---- budget / reports ----
    def get_budget(self, household_id: str, month: str | None) -> Budget:
        groups = budget_engine.build_groups(self._defs(household_id), self._household_budget(household_id)["spent"])
        return Budget(
            month=month or DEFAULT_MONTH,
            scope_label=self._data["households"][household_id]["name"],
            ready_to_assign=0.0,
            groups=[{"name": g["name"], "categories": g["categories"]} for g in groups],
        )

    def set_budget(self, household_id: str, category_id: str, budgeted: float) -> bool:
        b = self._household_budget(household_id)
        if category_id not in b["budgeted"]:
            return False
        b["budgeted"][category_id] = round(budgeted, 2)
        self._save()
        return True

    def spending_report(self, household_id: str, month: str | None) -> SpendingReport:
        defs = self._defs(household_id)
        spent = self._household_budget(household_id)["spent"]
        tb, ts = budget_engine.totals(defs, spent)
        cats = [
            Category(id=c.id, name=c.name, budgeted=round(c.budgeted, 2), spent=round(spent.get(c.id, 0.0), 2))
            for c in defs
        ]
        return SpendingReport(month=month or DEFAULT_MONTH, total_spent=ts, total_budget=tb, categories=cats)

    # ---- transactions ----
    def list_transactions(self, household_id: str, limit: int, offset: int) -> list[Transaction]:
        rows = sorted(self._household_budget(household_id)["transactions"], key=lambda t: t["occurred_on"], reverse=True)
        return [Transaction(**t) for t in rows[offset : offset + limit]]

    # ---- receipts ----
    def known_category_names(self, household_id: str) -> set[str]:
        return {c["name"] for c in self._household_budget(household_id)["categories"]}

    def category_id_by_name(self, household_id: str, name: str) -> str | None:
        for c in self._household_budget(household_id)["categories"]:
            if c["name"] == name:
                return c["id"]
        return None

    def presign_receipt(self, household_id: str, filename: str, content_type: str) -> PresignResponse:
        rid = _uid()
        image_key = f"receipts/{household_id}/{rid}/{filename}"
        url = object_storage.presign_put(image_key, self.settings)
        self._household_budget(household_id)["receipts"][rid] = {
            "id": rid, "image_key": image_key, "merchant": None, "total": None,
            "status": "uploaded", "line_items": [],
        }
        self._save()
        return PresignResponse(receipt_id=rid, upload_url=url, image_key=image_key)

    def get_receipt(self, household_id: str, receipt_id: str) -> Receipt | None:
        r = self._household_budget(household_id)["receipts"].get(receipt_id)
        if not r:
            return None
        return Receipt(id=r["id"], merchant=r["merchant"], total=r["total"], status=r["status"])

    def start_parse(self, household_id: str, receipt_id: str) -> Receipt | None:
        r = self._household_budget(household_id)["receipts"].get(receipt_id)
        if not r:
            return None
        r["status"] = "parsing"
        self._save()
        return Receipt(id=r["id"], merchant=r["merchant"], total=r["total"], status=r["status"])

    def set_parsed(self, household_id: str, receipt_id: str, merchant: str, total: float, items: list[dict]) -> None:
        r = self._household_budget(household_id)["receipts"].get(receipt_id)
        if not r:
            return
        stored = [{"id": _uid(), **it} for it in items]
        r.update({"merchant": merchant, "total": total, "line_items": stored, "status": "reviewed"})
        self._save()

    def get_line_items(self, household_id: str, receipt_id: str) -> list[LineItem]:
        r = self._household_budget(household_id)["receipts"].get(receipt_id)
        return [LineItem(**li) for li in r["line_items"]] if r else []

    def patch_line_item(self, household_id: str, line_item_id: str, patch: LineItemPatch) -> LineItem | None:
        for r in self._household_budget(household_id)["receipts"].values():
            for li in r["line_items"]:
                if li["id"] == line_item_id:
                    if patch.category_id is not None:
                        li["category_id"] = patch.category_id
                        li["assigned_by"] = "user"
                        li["confidence"] = 1.0
                    if patch.amount is not None:
                        li["amount"] = patch.amount
                    self._save()
                    return LineItem(**li)
        return None

    def commit_receipt(self, household_id: str, receipt_id: str) -> CommitResult | None:
        b = self._household_budget(household_id)
        r = b["receipts"].get(receipt_id)
        if not r or not r["line_items"]:
            return None
        amount = round(sum(abs(li["amount"]) for li in r["line_items"]), 2)
        tx_id = _uid()
        b["transactions"].append({
            "id": tx_id, "occurred_on": dt.date.today().isoformat(),
            "amount": amount, "merchant": r["merchant"], "receipt_id": receipt_id,
        })
        for li in r["line_items"]:
            cid = li.get("category_id")
            if cid in b["spent"]:
                b["spent"][cid] = round(b["spent"][cid] + abs(li["amount"]), 2)
        r["status"] = "committed"
        self._save()
        return CommitResult(transaction_id=tx_id, committed_line_items=len(r["line_items"]))

    # ---- accounts ----
    def link_account(self, household_id: str, provider: str, public_token: str | None) -> Account:
        from app.services.bank_sync import link_account as _link

        linked = _link(provider, public_token)
        return Account(id=_uid(), provider=linked.provider, name=linked.name, currency=linked.currency)


# Type alias used by the API layer.
Store = InMemoryStore


@lru_cache
def get_store() -> Store:
    settings = get_settings()
    if settings.use_postgres:
        raise NotImplementedError(
            "Multi-user/household auth is implemented for memory mode. "
            "Run with APP_PERSISTENCE=memory (default). Postgres-mode auth is a follow-up."
        )
    return InMemoryStore()
