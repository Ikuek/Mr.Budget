"""Seed of default categories + initial spent amounts (from the design's data.js).

Used both for memory-mode initial data and the PostgreSQL seed.
`initial_spent` represents "already-committed past activity" and grows as receipts are committed.
"""

from __future__ import annotations

from dataclasses import dataclass

# (group_name, [(name, budgeted, initial_spent), ...])
DEFAULT_GROUPS: list[tuple[str, list[tuple[str, float, float]]]] = [
    ("Immediate Obligations", [
        ("Rent / Mortgage", 2150.0, 2150.0),
        ("Electric", 120.0, 86.42),
        ("Water & Trash", 85.0, 85.0),
        ("Internet", 70.0, 70.0),
        ("Groceries", 800.0, 612.18),
        ("Pharmacy", 90.0, 71.49),
    ]),
    ("True Expenses", [
        ("Auto Maintenance", 110.0, 0.0),
        ("Household", 180.0, 156.94),
        ("Medical", 150.0, 40.0),
        ("Insurance", 240.0, 0.0),
        ("Home Maintenance", 100.0, 38.20),
    ]),
    ("Quality of Life", [
        ("Dining Out", 220.0, 198.65),
        ("Electronics", 120.0, 35.98),
        ("Hobbies", 90.0, 102.40),
        ("Subscriptions", 64.0, 64.0),
        ("Coffee Shops", 45.0, 31.75),
    ]),
]


@dataclass
class SeedCategory:
    id: str
    group_name: str
    name: str
    sort_order: int
    budgeted: float
    initial_spent: float


def seeded_categories() -> list[SeedCategory]:
    out: list[SeedCategory] = []
    i = 0
    for gname, cats in DEFAULT_GROUPS:
        for name, budgeted, spent in cats:
            i += 1
            out.append(SeedCategory(f"cat-{i:02d}", gname, name, i, budgeted, spent))
    return out
