"""Parse-job progress pub/sub (the SSE source).

The design doc uses Redis job state as the SSE source. This scaffold assumes a single process and
uses an in-process bus (swap in Redis pub/sub for multiple processes).
"""

from __future__ import annotations

import asyncio


class JobBus:
    def __init__(self) -> None:
        self._subs: dict[str, set[asyncio.Queue]] = {}

    def subscribe(self, receipt_id: str) -> asyncio.Queue:
        q: asyncio.Queue = asyncio.Queue()
        self._subs.setdefault(receipt_id, set()).add(q)
        return q

    def unsubscribe(self, receipt_id: str, q: asyncio.Queue) -> None:
        subs = self._subs.get(receipt_id)
        if subs:
            subs.discard(q)
            if not subs:
                self._subs.pop(receipt_id, None)

    def publish(self, receipt_id: str, event: dict) -> None:
        for q in list(self._subs.get(receipt_id, ())):
            q.put_nowait(event)


job_bus = JobBus()
