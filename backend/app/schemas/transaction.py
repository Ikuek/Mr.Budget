"""Transaction register schemas."""

from __future__ import annotations

from pydantic import BaseModel


class Transaction(BaseModel):
    id: str
    occurred_on: str
    amount: float
    merchant: str | None = None
    receipt_id: str | None = None
