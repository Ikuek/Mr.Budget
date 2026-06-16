"""BE-02 receipt parsing API + SSE progress streaming, and line-item fetch/edit/commit.

All household-scoped except the SSE progress stream, which only relays job
progress keyed by the (unguessable) receipt_id so it works with EventSource
(which cannot send an Authorization header).

Endpoints (design doc "6. API"):
  POST   /api/receipts:presign
  POST   /api/receipts/{id}:parse
  GET    /api/receipts/{id}/events        (SSE)
  GET    /api/receipts/{id}/line-items
  PATCH  /api/line-items/{id}
  POST   /api/receipts/{id}:commit
"""

from __future__ import annotations

import asyncio
import json

from fastapi import APIRouter, Depends, HTTPException, Request
from fastapi.responses import StreamingResponse

from app.api.deps import get_current_user
from app.config import Settings, get_settings
from app.schemas.receipt import (
    CommitResult,
    LineItem,
    LineItemPatch,
    PresignRequest,
    PresignResponse,
    Receipt,
)
from app.services.store import Store, get_store
from app.workers.job_bus import job_bus
from app.workers.parse_worker import run_parse_job

router = APIRouter(prefix="/api", tags=["receipts"])


@router.post("/receipts:presign", response_model=PresignResponse)
def presign(
    body: PresignRequest, user: dict = Depends(get_current_user), store: Store = Depends(get_store)
) -> PresignResponse:
    return store.presign_receipt(user["household_id"], body.filename, body.content_type)


@router.post("/receipts/{receipt_id}:parse", response_model=Receipt, status_code=202)
async def parse(
    receipt_id: str,
    user: dict = Depends(get_current_user),
    store: Store = Depends(get_store),
    settings: Settings = Depends(get_settings),
) -> Receipt:
    hid = user["household_id"]
    receipt = store.start_parse(hid, receipt_id)
    if receipt is None:
        raise HTTPException(status_code=404, detail="receipt not found")
    asyncio.create_task(run_parse_job(store, hid, receipt_id, None, settings))
    return receipt


def _sse(data: dict) -> str:
    return f"data: {json.dumps(data, ensure_ascii=False)}\n\n"


@router.get("/receipts/{receipt_id}/events")
async def events(receipt_id: str, request: Request) -> StreamingResponse:
    async def gen():
        queue = job_bus.subscribe(receipt_id)
        try:
            yield _sse({"status": "connected", "receipt_id": receipt_id})
            while True:
                if await request.is_disconnected():
                    break
                try:
                    event = await asyncio.wait_for(queue.get(), timeout=15)
                except asyncio.TimeoutError:
                    yield ": keepalive\n\n"
                    continue
                yield _sse(event)
                if event.get("status") in {"done", "committed", "error"}:
                    break
        finally:
            job_bus.unsubscribe(receipt_id, queue)

    return StreamingResponse(
        gen(),
        media_type="text/event-stream",
        headers={"Cache-Control": "no-cache", "Connection": "keep-alive", "X-Accel-Buffering": "no"},
    )


@router.get("/receipts/{receipt_id}/line-items", response_model=list[LineItem])
def line_items(
    receipt_id: str, user: dict = Depends(get_current_user), store: Store = Depends(get_store)
) -> list[LineItem]:
    return store.get_line_items(user["household_id"], receipt_id)


@router.patch("/line-items/{line_item_id}", response_model=LineItem)
def patch_line_item(
    line_item_id: str,
    patch: LineItemPatch,
    user: dict = Depends(get_current_user),
    store: Store = Depends(get_store),
) -> LineItem:
    updated = store.patch_line_item(user["household_id"], line_item_id, patch)
    if updated is None:
        raise HTTPException(status_code=404, detail="line item not found")
    return updated


@router.post("/receipts/{receipt_id}:commit", response_model=CommitResult)
def commit(
    receipt_id: str, user: dict = Depends(get_current_user), store: Store = Depends(get_store)
) -> CommitResult:
    result = store.commit_receipt(user["household_id"], receipt_id)
    if result is None:
        raise HTTPException(status_code=400, detail="nothing to commit")
    job_bus.publish(receipt_id, {"status": "committed", "transaction_id": result.transaction_id})
    return result
