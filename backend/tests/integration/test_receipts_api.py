"""Integration test for the BE-02 receipt-parsing flow (API + store, memory mode).

Runs through the API (presign/line-items/patch/commit/budget) and the parse worker
(run_parse_job), verifying that budget impact is applied per line, scoped to the
authenticated user's household.
"""

from __future__ import annotations

from app.config import get_settings
from app.services.store import get_store
from app.workers.parse_worker import run_parse_job


def _total_spent(budget: dict) -> float:
    return round(sum(c["spent"] for g in budget["groups"] for c in g["categories"]), 2)


async def test_receipt_split_flow_updates_budget(client, auth):
    headers, household_id = auth()

    # fresh household -> nothing spent yet
    before = client.get("/api/budget", headers=headers).json()
    assert before["scope_label"] == "Owner's Budget"
    assert _total_spent(before) == 0.0

    # 1) presign
    pres = client.post("/api/receipts:presign", json={"filename": "costco.jpg"}, headers=headers).json()
    rid = pres["receipt_id"]

    # 2) parse (run the worker directly = verify without waiting on SSE/async)
    store = get_store()
    store.start_parse(household_id, rid)
    await run_parse_job(store, household_id, rid, None, get_settings())

    # 3) fetch line items (12 rows, Costco sample)
    items = client.get(f"/api/receipts/{rid}/line-items", headers=headers).json()
    assert len(items) == 12
    hdmi = next(i for i in items if "HDMI" in i["raw_name"])
    assert hdmi["category_guess"] == "Electronics"

    # 4) user-correct a low-confidence row (PATCH)
    elec_id = store.category_id_by_name(household_id, "Electronics")
    patched = client.patch(f"/api/line-items/{hdmi['id']}", json={"category_id": elec_id}, headers=headers).json()
    assert patched["assigned_by"] == "user"

    # 5) commit -> create a transaction
    res = client.post(f"/api/receipts/{rid}:commit", headers=headers).json()
    assert res["committed_line_items"] == 12

    # 6) apply to budget (+ receipt total 209.86)
    after = client.get("/api/budget", headers=headers).json()
    assert _total_spent(after) == 209.86

    # 7) one entry in the transaction list
    txs = client.get("/api/transactions", headers=headers).json()
    assert len(txs) == 1
    assert txs[0]["amount"] == 209.86


def test_endpoints_require_auth(client):
    assert client.get("/api/budget").status_code == 401
    assert client.get("/api/transactions").status_code == 401
    assert client.post("/api/receipts:presign", json={"filename": "x.jpg"}).status_code == 401
