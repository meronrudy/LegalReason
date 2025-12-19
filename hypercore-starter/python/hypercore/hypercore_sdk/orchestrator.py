from __future__ import annotations
import json
from typing import Any, Dict, Optional, List

import hypercore  # compiled extension
from .session import Session, now_iso

__all__ = [
    "OrchestratorEngine",
    "OrchestratorSettlement",
]


class OrchestratorEngine:
    """
    Thin orchestrator wrapper over the compiled hypercore.Engine.
    Injects session metadata and idempotency composition for Stripe meters.
    """

    def __init__(self, session: Session) -> None:
        self._session = session
        self._engine = hypercore.Engine()

    def run_reasoning(self, frozen_graph: Any, claim: Dict[str, Any], options: Dict[str, Any]) -> Dict[str, Any]:
        result_s = self._engine.run_reasoning(frozen_graph, json.dumps(claim), json.dumps(options))
        payload = json.loads(result_s)

        # Compose Stripe idempotency keys per meter line
        stripe_meters: List[Dict[str, Any]] = payload.get("stripe_meters", [])
        stripe_idempotency_keys = {
            m.get("key", ""): self._session.stripe_key(m.get("key", "")) for m in stripe_meters
        }

        # analysis wrapper is already versioned by Rust export
        analysis = payload.get("analysis", {})
        analysis_time = analysis.get("analysis_time") or now_iso()
        api_version = analysis.get("api_version") or "0.1.0"

        # Return contract-shaped dict
        out = {
            "api_version": api_version,
            "request_id": self._session.request_id,
            "account_id": self._session.account_id,
            "idempotency_key": self._session.idempotency_key,
            "analysis_time": analysis_time,
            "analysis": analysis,
            "meter": payload.get("meter", {}),
            "stripe_meters": stripe_meters,
            "stripe_idempotency_keys": stripe_idempotency_keys,
        }
        return out


class OrchestratorSettlement:
    """
    Thin wrapper around hypercore.Settlement without duplicating logic.
    """

    def __init__(self) -> None:
        self._settle = hypercore.Settlement()

    def create_value_flow(self, intent: Dict[str, Any]) -> Dict[str, Any]:
        s = json.dumps(intent)
        out = self._settle.create_value_flow(s)
        return json.loads(out)

    def post_value_flow(self, value_flow: Dict[str, Any]) -> Dict[str, Any]:
        s = json.dumps(value_flow)
        out = self._settle.post_value_flow(s)
        return json.loads(out)

    def close_window(self, window: Dict[str, Any]) -> Dict[str, Any]:
        s = json.dumps(window)
        out = self._settle.close_window(s)
        return json.loads(out)

    def prove(self, window: Dict[str, Any], index: int) -> Dict[str, Any]:
        s = json.dumps(window)
        out = self._settle.prove(s, index)
        return json.loads(out)