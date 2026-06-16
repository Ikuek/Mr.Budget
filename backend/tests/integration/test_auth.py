"""Auth + household sharing tests (BE-01)."""

from __future__ import annotations


def _reg(client, email, pw="pw123456", name=None, code=None):
    payload = {"email": email, "password": pw}
    if name:
        payload["display_name"] = name
    if code:
        payload["invite_code"] = code
    return client.post("/api/auth/register", json=payload)


def test_register_creates_household_and_owner(client):
    r = _reg(client, "mom@example.com", name="Mom")
    assert r.status_code == 200
    user = r.json()["user"]
    assert user["role"] == "owner"
    assert user["household_name"] == "Mom's Budget"


def test_invite_code_joins_same_household_and_shares_budget(client):
    owner = _reg(client, "mom@example.com", name="Mom").json()
    ot = {"Authorization": f"Bearer {owner['token']}"}

    code = client.get("/api/household", headers=ot).json()["invite_code"]
    assert code

    member = _reg(client, "dad@example.com", name="Dad", code=code).json()
    mt = {"Authorization": f"Bearer {member['token']}"}
    assert member["user"]["role"] == "member"
    assert member["user"]["household_id"] == owner["user"]["household_id"]

    # owner edits a budget -> member sees the same value
    b = client.get("/api/budget", headers=ot).json()
    groceries = next(c for g in b["groups"] for c in g["categories"] if c["name"] == "Groceries")
    client.patch(f"/api/categories/{groceries['id']}/budget", json={"budgeted": 1234.0}, headers=ot)
    b2 = client.get("/api/budget", headers=mt).json()
    g2 = next(c for g in b2["groups"] for c in g["categories"] if c["name"] == "Groceries")
    assert g2["budgeted"] == 1234.0


def test_invalid_invite_code_rejected(client):
    r = _reg(client, "x@example.com", code="nope")
    assert r.status_code == 400


def test_duplicate_email_rejected(client):
    _reg(client, "a@example.com")
    assert _reg(client, "a@example.com").status_code == 400


def test_owner_only_member_management(client):
    owner = _reg(client, "owner@example.com").json()
    ot = {"Authorization": f"Bearer {owner['token']}"}
    code = client.get("/api/household", headers=ot).json()["invite_code"]
    member = _reg(client, "m@example.com", code=code).json()
    mt = {"Authorization": f"Bearer {member['token']}"}

    # member cannot rotate the invite or see the code
    assert client.post("/api/household/invite:rotate", headers=mt).status_code == 403
    assert client.get("/api/household", headers=mt).json()["invite_code"] is None

    # owner removes member -> member token invalidated
    assert client.delete(f"/api/household/members/{member['user']['id']}", headers=ot).status_code == 204
    assert client.get("/api/budget", headers=mt).status_code == 401


def test_login_flow(client):
    _reg(client, "u@example.com", pw="secret123")
    assert client.post("/api/auth/login", json={"email": "u@example.com", "password": "wrong"}).status_code == 401
    ok = client.post("/api/auth/login", json={"email": "u@example.com", "password": "secret123"})
    assert ok.status_code == 200
    token = ok.json()["token"]
    me = client.get("/api/auth/me", headers={"Authorization": f"Bearer {token}"})
    assert me.status_code == 200 and me.json()["email"] == "u@example.com"
