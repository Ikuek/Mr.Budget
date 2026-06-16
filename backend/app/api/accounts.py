"""Account-linking API (Plaid/MX). Starts linking and exchanges tokens (stub)."""

from __future__ import annotations

from fastapi import APIRouter, Depends

from app.api.deps import get_current_user
from app.schemas.account import Account, AccountLinkRequest
from app.services.store import Store, get_store

router = APIRouter(prefix="/api", tags=["accounts"])


@router.post("/accounts:link", response_model=Account)
def link_account(
    body: AccountLinkRequest, user: dict = Depends(get_current_user), store: Store = Depends(get_store)
) -> Account:
    return store.link_account(user["household_id"], body.provider, body.public_token)
