"""Asynchronous parse job worker (BE-02).

Extracts line items with receipt_parser -> normalizes to existing categories with
category_assigner -> saves to the store (scoped to the household).
Progress is streamed via SSE through job_bus (uploaded->parsing->done).
"""

from __future__ import annotations

import asyncio

from app.config import Settings
from app.services.category_assigner import normalize
from app.services.receipt_parser import parse_receipt
from app.workers.job_bus import job_bus


async def run_parse_job(
    store, household_id: str, receipt_id: str, image_key: str | None, settings: Settings
) -> None:
    try:
        job_bus.publish(receipt_id, {"status": "parsing", "progress": 10, "message": "Reading the image"})
        await asyncio.sleep(0.4)  # small pause for perceived responsiveness (unnecessary with a real LLM)

        result = await parse_receipt(image_key, settings)
        job_bus.publish(receipt_id, {"status": "parsing", "progress": 55, "message": "Extracting line items"})
        await asyncio.sleep(0.3)

        known = store.known_category_names(household_id)
        items: list[dict] = []
        for li in result.line_items:
            cat_name, conf = normalize(
                li.raw_name, li.category_guess, li.confidence, known_categories=known
            )
            items.append(
                {
                    "raw_name": li.raw_name,
                    "amount": li.amount,
                    "category_id": store.category_id_by_name(household_id, cat_name),
                    "category_guess": cat_name,
                    "confidence": round(conf, 3),
                    "assigned_by": "ai",
                }
            )

        store.set_parsed(household_id, receipt_id, result.merchant, result.total, items)
        job_bus.publish(
            receipt_id,
            {"status": "done", "progress": 100, "message": "Done", "count": len(items)},
        )
    except Exception as exc:  # noqa: BLE001
        job_bus.publish(receipt_id, {"status": "error", "message": str(exc)})
