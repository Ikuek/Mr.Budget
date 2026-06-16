"""BE-03 budget engine — per-category budget-impact calculation and aggregation.

Implemented as pure functions, reused by both the in-memory and PostgreSQL implementations
(aggregating line-item->category assignment per row to compute Budgeted/Activity(spent)/Available).
"""

from __future__ import annotations

from collections import defaultdict
from dataclasses import dataclass


@dataclass(frozen=True)
class CategoryDef:
    """Category definition (passed from the persistence layer)."""

    id: str
    group_name: str
    name: str
    sort_order: int
    budgeted: float


def spent_by_category(line_items: list[tuple[str | None, float]]) -> dict[str, float]:
    """Sum committed line items `(category_id, amount)` per category_id."""
    totals: dict[str, float] = defaultdict(float)
    for category_id, amount in line_items:
        if category_id is None:
            continue
        totals[category_id] += abs(amount)
    return {k: round(v, 2) for k, v in totals.items()}


def build_groups(categories: list[CategoryDef], spent: dict[str, float]) -> list[dict]:
    """Build the group->category budget-view structure from category definitions + spent amounts."""
    grouped: dict[str, list[CategoryDef]] = defaultdict(list)
    order: list[str] = []
    for c in sorted(categories, key=lambda c: c.sort_order):
        if c.group_name not in grouped:
            order.append(c.group_name)
        grouped[c.group_name].append(c)

    groups: list[dict] = []
    for gname in order:
        cats = [
            {
                "id": c.id,
                "name": c.name,
                "budgeted": round(c.budgeted, 2),
                "spent": round(spent.get(c.id, 0.0), 2),
            }
            for c in grouped[gname]
        ]
        groups.append({"name": gname, "categories": cats})
    return groups


def available(budgeted: float, spent: float) -> float:
    """Available = budgeted - spent."""
    return round(budgeted - spent, 2)


def totals(categories: list[CategoryDef], spent: dict[str, float]) -> tuple[float, float]:
    """Return (total_budget, total_spent)."""
    tb = round(sum(c.budgeted for c in categories), 2)
    ts = round(sum(spent.get(c.id, 0.0) for c in categories), 2)
    return tb, ts
