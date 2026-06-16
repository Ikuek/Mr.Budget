"""Shared pytest fixtures (auth-aware, isolated, no file persistence)."""

from __future__ import annotations

import os

# Disable on-disk persistence and force memory mode before the app is imported.
os.environ["DATA_FILE"] = ""
os.environ["APP_PERSISTENCE"] = "memory"

import pytest
from fastapi.testclient import TestClient

from app.config import get_settings
from app.main import app
from app.services.store import get_store


@pytest.fixture(autouse=True)
def fresh_store():
    """Recreate the Store for each test to isolate state."""
    get_settings.cache_clear()
    get_store.cache_clear()
    yield
    get_store.cache_clear()


@pytest.fixture
def client() -> TestClient:
    return TestClient(app)


@pytest.fixture
def auth(client: TestClient):
    """Register a fresh owner and return (headers, household_id)."""

    def _register(email: str = "owner@example.com", password: str = "pw123456", name: str = "Owner"):
        r = client.post(
            "/api/auth/register",
            json={"email": email, "password": password, "display_name": name},
        )
        assert r.status_code == 200, r.text
        body = r.json()
        return {"Authorization": f"Bearer {body['token']}"}, body["user"]["household_id"]

    return _register
