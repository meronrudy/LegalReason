import json
import hypercore

hb = hypercore.HypergraphBuilder()
n1 = hb.add_node("Fact", json.dumps({"fact": "A"}), None)
n2 = hb.add_node("Fact", json.dumps({"fact": "B"}), None)
n3 = hb.add_node("Rule", json.dumps({"rule": "A and B -> C"}), None)
hb.add_rule_edge([n1, n2], n3, json.dumps({"kind": "implication"}))
fg = hb.freeze()

engine = hypercore.Engine()
claim = {"ask": "C", "context": {"A": True, "B": True}}
options = {"jurisdiction": "US", "as_of_valid_time": None, "as_of_tx_time": None, "max_steps": 50}

out = engine.run_reasoning(fg, json.dumps(claim), json.dumps(options))
print(json.dumps(json.loads(out), indent=2))
