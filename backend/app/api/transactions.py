"""Transactions API. Household-scoped transaction register (list)."""

from __future__ import annotations

from fastapi import APIRouter, Depends

from app.api.deps import get_current_user
from app.schemas.transaction import Transaction
from app.services.store import Store, get_store

router = APIRouter(prefix="/api", tags=["transactions"])


@router.get("/transactions", response_model=list[Transaction])
def list_transactions(
    limit: int = 50,
    offset: int = 0,
    user: dict = Depends(get_current_user),
    store: Store = Depends(get_store),
) -> list[Transaction]:
    return store.list_transactions(user["household_id"], limit, offset)
