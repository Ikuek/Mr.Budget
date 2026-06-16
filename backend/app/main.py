"""FastAPI startup and router registration (design doc "2. Architecture / 4. Components / 6. API").

Layers: API/BFF(FastAPI) -> domain/services(services) -> data(db/store).
Persistence switches between memory / postgres via APP_PERSISTENCE (default memory).
"""

from __future__ import annotations

from fastapi import FastAPI
from fastapi.middleware.cors import CORSMiddleware

from app.api import accounts, auth, budget, receipts, reports, transactions
from app.config import get_settings

settings = get_settings()

app = FastAPI(title=settings.app_name, version="1.0")

app.add_middleware(
    CORSMiddleware,
    allow_origins=settings.cors_origins,
    allow_credentials=True,
    allow_methods=["*"],
    allow_headers=["*"],
)

# Register routers
app.include_router(auth.router)
app.include_router(budget.router)
app.include_router(receipts.router)
app.include_router(transactions.router)
app.include_router(accounts.router)
app.include_router(reports.router)


@app.get("/")
def root():
    return {"message": settings.app_name, "persistence": settings.persistence}


@app.get("/health")
def health():
    return {"status": "ok"}
