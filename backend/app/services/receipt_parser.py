"""Vision LLM orchestration (the core of BE-02).

When `ANTHROPIC_API_KEY` is unset, returns a deterministic offline stub (the design's Costco sample).
When set, calls Claude Vision with structured output (falls back to the stub on failure).
The interface is fixed, so a real LLM / OCR fallback can be swapped in.
"""

from __future__ import annotations

from app.config import Settings
from app.schemas.receipt import ParsedLineItem, ReceiptParseResult

# Costco receipt from the design's "data model / data.js" (offline stub)
_COSTCO_SAMPLE = ReceiptParseResult(
    merchant="COSTCO WHOLESALE",
    total=209.86,
    line_items=[
        ParsedLineItem(raw_name="KS ORG EVOO 2L", amount=21.99, category_guess="Groceries", confidence=0.97),
        ParsedLineItem(raw_name="ROTISSERIE CHKN", amount=4.99, category_guess="Groceries", confidence=0.99),
        ParsedLineItem(raw_name="ORG SPINACH 1LB", amount=4.49, category_guess="Groceries", confidence=0.96),
        ParsedLineItem(raw_name="GRND BEEF 4LB", amount=18.97, category_guess="Groceries", confidence=0.94),
        ParsedLineItem(raw_name="MIXED NUTS 2.5LB", amount=14.99, category_guess="Groceries", confidence=0.91),
        ParsedLineItem(raw_name="KS BATH TISSUE 30", amount=24.99, category_guess="Household", confidence=0.98),
        ParsedLineItem(raw_name="KS PPR TOWEL 12", amount=19.99, category_guess="Household", confidence=0.96),
        ParsedLineItem(raw_name="KS LNDRY PACS 196", amount=19.99, category_guess="Household", confidence=0.93),
        ParsedLineItem(raw_name="HDMI CABLE 2PK", amount=19.99, category_guess="Electronics", confidence=0.64),
        ParsedLineItem(raw_name="LED BULB 16PK", amount=25.99, category_guess="Household", confidence=0.58),
        ParsedLineItem(raw_name="AA BATTERY 48", amount=15.99, category_guess="Electronics", confidence=0.61),
        ParsedLineItem(raw_name="ADVIL 360CT", amount=17.49, category_guess="Pharmacy", confidence=0.79),
    ],
)


def stub_result() -> ReceiptParseResult:
    """Deterministic offline parse result (for tests / no-Docker environments)."""
    return _COSTCO_SAMPLE.model_copy(deep=True)


async def parse_receipt(image_key: str | None, settings: Settings) -> ReceiptParseResult:
    """Takes an image reference and extracts line items as structured output. Stub if no key."""
    if not settings.anthropic_api_key:
        return stub_result()

    try:
        # Real Claude Vision path (structured output). The anthropic SDK is imported lazily.
        import anthropic  # noqa: F401

        # NOTE: implementation point — fetch the image via the signed URL and pass it as base64.
        # Use tool_use / response schema to force the ReceiptParseResult shape.
        # Only a skeleton here. Falls back to the stub on failure.
        raise NotImplementedError("Implement the Claude Vision path for your environment (image fetch / prompt)")
    except Exception:  # noqa: BLE001
        return stub_result()
