import json
import hypercore

settle = hypercore.Settlement()

intent = {
  "account_id": "acct_demo",
  "request_id": "req_001",
  "contributors": [
    {"did": "did:example:alice", "share_bps": 7000, "destination": "wallet_alice"},
    {"did": "did:example:bob", "share_bps": 3000, "destination": "wallet_bob"},
  ],
  "amount": {"currency": "USD", "value": "10.00"},
  "provenance_id": "prov_bundle_123",
  "memo": "demo value flow",
  "created_at": None
}

vf = json.loads(settle.create_value_flow(json.dumps(intent)))
print("value_flow:", json.dumps(vf, indent=2))

receipt = json.loads(settle.post_value_flow(json.dumps(vf)))
print("receipt:", json.dumps(receipt, indent=2))

window = {"window_id": "w_2025-12-19", "start": "2025-12-19T00:00:00Z", "end": "2025-12-20T00:00:00Z"}
batch = json.loads(settle.close_window(json.dumps(window)))
print("batch:", json.dumps(batch, indent=2))

proof0 = json.loads(settle.prove(json.dumps(window), 0))
print("proof index 0:", json.dumps(proof0, indent=2))
