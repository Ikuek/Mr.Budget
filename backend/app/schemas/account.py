"""Account-linking schemas (Plaid/MX)."""

from __future__ import annotations

from pydantic import BaseModel


class AccountLinkRequest(BaseModel):
    provider: str  # plaid / mx
    public_token: str | None = None


class Account(BaseModel):
    id: str
    provider: str
    name: str | None = None
    currency: str = "USD"
