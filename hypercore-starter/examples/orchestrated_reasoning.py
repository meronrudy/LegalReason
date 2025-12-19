import json
from hypercore import HypergraphBuilder
from hypercore_sdk import Session, OrchestratorEngine

# Build a minimal graph
hb = HypergraphBuilder()
na = hb.add_node("Fact", json.dumps({"fact": "A"}), None)
nb = hb.add_node("Fact", json.dumps({"fact": "B"}), None)
nh = hb.add_node("Rule", json.dumps({"rule": "A and B -> C"}), None)
hb.add_rule_edge([na, nb], nh, json.dumps({"kind": "implication"}))
fg = hb.freeze()

# Session + orchestrated reasoning
session = Session(account_id="acct_demo", request_id="req_123", idempotency_key="idem_123")
engine = OrchestratorEngine(session)
claim = {"ask": "C", "context": {"A": True, "B": True}}
options = {"jurisdiction": "US", "as_of_valid_time": None, "as_of_tx_time": None, "max_steps": 50}

out = engine.run_reasoning(fg, claim, options)
print(json.dumps(out, indent=2))