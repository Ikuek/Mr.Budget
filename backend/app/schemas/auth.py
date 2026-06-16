"""Authentication + household membership schemas (BE-01)."""

from __future__ import annotations

from pydantic import BaseModel, EmailStr


class RegisterRequest(BaseModel):
    email: EmailStr
    password: str
    display_name: str | None = None
    # If provided and valid, the new user joins that household as a member.
    # If omitted, a new household is created and the user becomes its owner.
    invite_code: str | None = None


class LoginRequest(BaseModel):
    email: EmailStr
    password: str


class UserOut(BaseModel):
    id: str
    email: str
    display_name: str | None = None
    household_id: str
    household_name: str
    role: str  # owner / member


class AuthResponse(BaseModel):
    token: str
    user: UserOut


class Member(BaseModel):
    id: str
    email: str
    display_name: str | None = None
    role: str


class HouseholdOut(BaseModel):
    id: str
    name: str
    owner_id: str
    members: list[Member]
    # Only populated for the owner.
    invite_code: str | None = None


class InviteCodeOut(BaseModel):
    invite_code: str
