"""Budget-view schemas (GET /api/budget, /api/reports/spending)."""

from __future__ import annotations

from pydantic import BaseModel


class Category(BaseModel):
    id: str
    name: str
    budgeted: float
    spent: float


class Group(BaseModel):
    name: str
    categories: list[Category]


class Budget(BaseModel):
    month: str
    scope_label: str
    ready_to_assign: float
    groups: list[Group]


class SpendingReport(BaseModel):
    month: str
    total_spent: float
    total_budget: float
    categories: list[Category]


class BudgetUpdate(BaseModel):
    """Update a category's budgeted amount for the month."""

    budgeted: float
