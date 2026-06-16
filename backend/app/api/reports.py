"""Reports API. Household-scoped per-category spending totals and budget comparison."""

from __future__ import annotations

from fastapi import APIRouter, Depends

from app.api.deps import get_current_user
from app.schemas.budget import SpendingReport
from app.services.store import Store, get_store

router = APIRouter(prefix="/api", tags=["reports"])


@router.get("/reports/spending", response_model=SpendingReport)
def spending(
    month: str | None = None, user: dict = Depends(get_current_user), store: Store = Depends(get_store)
) -> SpendingReport:
    return store.spending_report(user["household_id"], month)
