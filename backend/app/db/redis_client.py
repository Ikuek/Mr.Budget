"""Redis connection + session store.

If Redis is available, sessions are stored in Redis (with TTL). Otherwise they fall back to an in-memory dict
so the app can still start (design doc "7. Redis cache usage: sessions").
"""

from __future__ import annotations

import secrets
from functools import lru_cache
from typing import Any

from app.config import get_settings


@lru_cache
def get_redis() -> Any | None:
    """redis.asyncio client (created lazily). None if unset/not installed."""
    settings = get_settings()
    try:
        import redis.asyncio as aioredis  # lazy import

        return aioredis.from_url(settings.redis_url, decode_responses=True)
    except Exception:  # noqa: BLE001
        return None


class SessionStore:
    """token -> user_id. Redis if available, otherwise an in-process dict."""

    def __init__(self) -> None:
        self._mem: dict[str, str] = {}

    async def create(self, user_id: str) -> str:
        token = secrets.token_urlsafe(32)
        redis = get_redis()
        if redis is not None:
            ttl = get_settings().session_ttl_seconds
            try:
                await redis.set(f"session:{token}", user_id, ex=ttl)
                return token
            except Exception:  # noqa: BLE001
                pass
        self._mem[token] = user_id
        return token

    async def resolve(self, token: str) -> str | None:
        redis = get_redis()
        if redis is not None:
            try:
                return await redis.get(f"session:{token}")
            except Exception:  # noqa: BLE001
                pass
        return self._mem.get(token)


session_store = SessionStore()
