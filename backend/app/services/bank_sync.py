"""BE-05 bank-sync worker — Plaid/MX periodic sync, dedup, transaction normalization (stub).

Real integration needs Plaid/MX token exchange and webhooks. This only provides the interface, and
`link_account` returns a dummy account. CSV/OFX/QIF import will also be added here in the future.
"""

from __future__ import annotations

from dataclasses import dataclass


@dataclass
class LinkedAccount:
    provider: str
    name: str
    currency: str = "USD"


def link_account(provider: str, public_token: str | None) -> LinkedAccount:
    """Start Plaid/MX linking (stub). A real implementation exchanges tokens and stores the item."""
    name = {"plaid": "Plaid Checking", "mx": "MX Checking"}.get(provider, "Linked Account")
    return LinkedAccount(provider=provider, name=name)


async def sync_transactions(account_id: str) -> list[dict]:
    """Periodic sync (stub). Intended to return deduplicated, normalized transactions."""
    return []
