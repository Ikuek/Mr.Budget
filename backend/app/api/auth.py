"""BE-01 auth + household membership.

- register: create an account. With a valid invite code -> join that household as
  a member; without a code -> create a new household and become its owner.
- login / logout / me
- household: members list + (owner) invite code rotate + remove member
"""

from __future__ import annotations

from fastapi import APIRouter, Depends, Header, HTTPException, Response

from app.api.deps import get_current_user, require_owner
from app.schemas.auth import (
    AuthResponse,
    HouseholdOut,
    InviteCodeOut,
    LoginRequest,
    RegisterRequest,
    UserOut,
)
from app.services.store import AuthError, Store, get_store

router = APIRouter(prefix="/api", tags=["auth"])


@router.post("/auth/register", response_model=AuthResponse)
def register(body: RegisterRequest, store: Store = Depends(get_store)) -> AuthResponse:
    try:
        return store.register(str(body.email), body.password, body.display_name, body.invite_code)
    except AuthError as e:
        raise HTTPException(status_code=400, detail=str(e)) from e


@router.post("/auth/login", response_model=AuthResponse)
def login(body: LoginRequest, store: Store = Depends(get_store)) -> AuthResponse:
    result = store.login(str(body.email), body.password)
    if result is None:
        raise HTTPException(status_code=401, detail="Invalid email or password")
    return result


@router.post("/auth/logout", status_code=204)
def logout(
    authorization: str | None = Header(default=None),
    store: Store = Depends(get_store),
) -> Response:
    if authorization and authorization.lower().startswith("bearer "):
        store.logout(authorization.split(" ", 1)[1].strip())
    return Response(status_code=204)


@router.get("/auth/me", response_model=UserOut)
def me(user: dict = Depends(get_current_user), store: Store = Depends(get_store)) -> UserOut:
    return store.me(user)


@router.get("/household", response_model=HouseholdOut)
def household(user: dict = Depends(get_current_user), store: Store = Depends(get_store)) -> HouseholdOut:
    return store.household_out(user["household_id"], user)


@router.post("/household/invite:rotate", response_model=InviteCodeOut)
def rotate_invite(owner: dict = Depends(require_owner), store: Store = Depends(get_store)) -> InviteCodeOut:
    return InviteCodeOut(invite_code=store.rotate_invite(owner["household_id"]))


@router.delete("/household/members/{member_id}", status_code=204)
def remove_member(
    member_id: str, owner: dict = Depends(require_owner), store: Store = Depends(get_store)
) -> Response:
    if not store.remove_member(owner["household_id"], member_id):
        raise HTTPException(status_code=400, detail="Cannot remove that member")
    return Response(status_code=204)
