"""Receipt / line-item schemas. Includes the Vision LLM structured output (ReceiptParseResult)."""

from __future__ import annotations

from pydantic import BaseModel, Field


# ---- Vision LLM structured output (design doc "6. API") ----
class ParsedLineItem(BaseModel):
    raw_name: str = Field(description="Raw line-item name from the receipt")
    amount: float = Field(description="Line-item amount")
    category_guess: str = Field(description="Guessed category name")
    confidence: float = Field(ge=0.0, le=1.0, description="Confidence 0.0-1.0")


class ReceiptParseResult(BaseModel):
    merchant: str
    total: float
    line_items: list[ParsedLineItem]


# ---- API I/O ----
class PresignRequest(BaseModel):
    filename: str
    content_type: str = "image/jpeg"


class PresignResponse(BaseModel):
    receipt_id: str
    upload_url: str
    image_key: str


class Receipt(BaseModel):
    id: str
    merchant: str | None = None
    total: float | None = None
    status: str  # uploaded / parsing / reviewed / committed


class LineItem(BaseModel):
    id: str
    raw_name: str
    amount: float
    category_id: str | None = None
    category_guess: str | None = None
    confidence: float | None = None
    assigned_by: str = "ai"  # ai / user


class LineItemPatch(BaseModel):
    category_id: str | None = None
    amount: float | None = None


class CommitResult(BaseModel):
    transaction_id: str
    committed_line_items: int
