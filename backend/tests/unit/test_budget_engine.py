"""Unit tests for the BE-03 budget engine."""

from __future__ import annotations

from app.services import budget_engine
from app.services.budget_engine import CategoryDef


def _defs() -> list[CategoryDef]:
    return [
        CategoryDef("c1", "Immediate Obligations", "Groceries", 1, 800.0),
        CategoryDef("c2", "Immediate Obligations", "Rent / Mortgage", 0, 2150.0),
        CategoryDef("c3", "Quality of Life", "Hobbies", 2, 90.0),
    ]


def test_spent_by_category_sums_abs_amounts():
    spent = budget_engine.spent_by_category([("c1", -21.99), ("c1", -4.99), ("c3", -102.40)])
    assert spent == {"c1": 26.98, "c3": 102.40}


def test_available_and_totals():
    assert budget_engine.available(800.0, 612.18) == 187.82
    tb, ts = budget_engine.totals(_defs(), {"c1": 612.18, "c3": 102.40})
    assert tb == 3040.0
    assert ts == 714.58


def test_build_groups_orders_by_sort_and_groups():
    groups = budget_engine.build_groups(_defs(), {"c1": 612.18})
    # The first group is Immediate Obligations, containing the lowest sort_order (Rent=0)
    assert groups[0]["name"] == "Immediate Obligations"
    names = [c["name"] for c in groups[0]["categories"]]
    assert names == ["Rent / Mortgage", "Groceries"]  # sort_order 0,1
    assert groups[0]["categories"][1]["spent"] == 612.18
