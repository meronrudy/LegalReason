from __future__ import annotations
from dataclasses import dataclass
from typing import Dict
from datetime import datetime, timezone

__all__ = ["Session", "now_iso"]


def now_iso() -> str:
    return datetime.now(timezone.utc).isoformat().replace("+00:00", "Z")


@dataclass(frozen=True)
class Session:
    account_id: str
    request_id: str
    idempotency_key: str

    def stripe_key(self, meter_key: str) -> str:
        """Compose Stripe idempotency key component for a meter line."""
        return f"{self.idempotency_key}:{meter_key}"