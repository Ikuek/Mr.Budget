"""Shared API dependencies — current-user resolution + owner guard."""

from __future__ import annotations

from fastapi import Depends, Header, HTTPException

from app.services.store import Store, get_store


def get_current_user(
    authorization: str | None = Header(default=None),
    store: Store = Depends(get_store),
) -> dict:
    """Resolve the bearer token to a user; 401 if missing/invalid."""
    if not authorization or not authorization.lower().startswith("bearer "):
        raise HTTPException(status_code=401, detail="Not authenticated")
    token = authorization.split(" ", 1)[1].strip()
    user = store.user_by_token(token)
    if user is None:
        raise HTTPException(status_code=401, detail="Invalid or expired token")
    return user


def require_owner(
    user: dict = Depends(get_current_user),
    store: Store = Depends(get_store),
) -> dict:
    """Like get_current_user but requires the household owner role."""
    if not store.is_owner(user["household_id"], user):
        raise HTTPException(status_code=403, detail="Owner only")
    return user
