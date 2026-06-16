"""Budget-view API. Monthly per-category Budgeted/Activity(spent)/Available (household-scoped)."""

from __future__ import annotations

from fastapi import APIRouter, Depends, HTTPException

from app.api.deps import get_current_user
from app.schemas.budget import Budget, BudgetUpdate
from app.services.store import Store, get_store

router = APIRouter(prefix="/api", tags=["budget"])


@router.get("/budget", response_model=Budget)
def get_budget(
    month: str | None = None, user: dict = Depends(get_current_user), store: Store = Depends(get_store)
) -> Budget:
    return store.get_budget(user["household_id"], month)


@router.patch("/categories/{category_id}/budget", response_model=Budget)
def update_category_budget(
    category_id: str,
    body: BudgetUpdate,
    user: dict = Depends(get_current_user),
    store: Store = Depends(get_store),
) -> Budget:
    """Set a category's budgeted amount for the month and return the updated budget."""
    if not store.set_budget(user["household_id"], category_id, body.budgeted):
        raise HTTPException(status_code=404, detail="category not found")
    return store.get_budget(user["household_id"], None)
