//! PyO3 FFI for the hypergraph engine.
//! Exposes `hypercore` module with `HypergraphBuilder`, `FrozenHypergraph`, `Engine`, and `Settlement`.
//! All functions return serialized JSON or typed wrappers; internal layouts remain private.
use pyo3::prelude::*;
use pyo3::types::{PyDict, PyString};
use engine_core as ec;
use settlement_core as sc;

fn py_err<T: std::fmt::Display>(e: T) -> PyErr {
    pyo3::exceptions::PyRuntimeError::new_err(e.to_string())
}

#[pyclass]
struct HypergraphBuilder {
    g: ec::DynamicGraph,
}

#[pymethods]
impl HypergraphBuilder {
    #[new]
    fn new() -> Self {
        Self { g: ec::DynamicGraph::new() }
    }

    fn add_node(&mut self, node_type: &str, payload_json: &str, prov_ref: Option<String>) -> PyResult<u64> {
        let payload: serde_json::Value = serde_json::from_str(payload_json).map_err(py_err)?;
        let nt = match node_type {
            "Fact" => ec::NodeType::Fact,
            "Rule" => ec::NodeType::Rule,
            "Statute" => ec::NodeType::Statute,
            "Case" => ec::NodeType::Case,
            "Entity" => ec::NodeType::Entity,
            "Argument" => ec::NodeType::Argument,
            "Norm" => ec::NodeType::Norm,
            other => ec::NodeType::Other(other.to_string()),
        };
        let id = self.g.add_node(nt, payload, None, prov_ref);
        Ok(id.0)
    }

    fn add_rule_edge(&mut self, tail: Vec<u64>, head: u64, payload_json: &str) -> PyResult<u64> {
        let payload: serde_json::Value = serde_json::from_str(payload_json).map_err(py_err)?;
        let tail_ids = tail.into_iter().map(ec::NodeId).collect();
        let edge_type = ec::HyperedgeType::RuleEdge { strength: None, jurisdiction: None, temporal: None };
        let id = self.g.add_hyperedge(edge_type, tail_ids, ec::NodeId(head), payload, None, None)
            .map_err(py_err)?;
        Ok(id.0)
    }

    fn freeze(&mut self) -> PyResult<FrozenHypergraph> {
        // take ownership by swapping with new
        let g = std::mem::take(&mut self.g);
        Ok(FrozenHypergraph { g: g.freeze() })
    }
}

#[pyclass]
struct FrozenHypergraph {
    g: ec::FrozenGraph,
}

#[pyclass]
struct Engine {
    last_meter: Option<ec::Meter>,
}

#[pymethods]
impl Engine {
    #[new]
    fn new() -> Self { Self { last_meter: None } }

    /// Run reasoning over a frozen hypergraph.
    ///
    /// text_signature = "(self, graph, claim_json: str, options_json: str) -> str"
    fn run_reasoning(&mut self, graph: &FrozenHypergraph, claim_json: &str, options_json: &str) -> PyResult<String> {
        let claim: serde_json::Value = serde_json::from_str(claim_json).map_err(py_err)?;
        let options: ec::ReasoningOptions = serde_json::from_str(options_json).map_err(py_err)?;
        let input = ec::ReasoningInput { claim, options };
        let mut meter = ec::Meter::default();
        let result = ec::run_reasoning(&graph.g, &input, &mut meter).map_err(py_err)?;
        let exported = ec::export_analysis(result);
        let out = serde_json::json!({
            "analysis": exported,
            "meter": meter.snapshot(),
            "stripe_meters": meter.to_stripe_meters(),
        });
        self.last_meter = Some(meter);
        Ok(out.to_string())
    }

    /// Return the last meter snapshot and stripe meters from the previous run.
    /// Returns an empty structure if run_reasoning has not been called.
    ///
    /// text_signature = "(self) -> str"
    fn get_meter(&self) -> PyResult<String> {
        let empty = ec::Meter::default();
        let m = self.last_meter.as_ref().unwrap_or(&empty);
        let out = serde_json::json!({
            "meter": m.snapshot(),
            "stripe_meters": m.to_stripe_meters(),
        });
        Ok(out.to_string())
    }
}

#[pyclass]
struct Settlement {
    ledger: sc::Ledger,
}

#[pymethods]
impl Settlement {
    #[new]
    fn new() -> Self { Self { ledger: sc::Ledger::new() } }

    fn create_value_flow(&self, intent_json: &str) -> PyResult<String> {
        let intent: sc::ValueFlowIntent = serde_json::from_str(intent_json).map_err(py_err)?;
        let vf = sc::create_value_flow(intent).map_err(py_err)?;
        Ok(serde_json::to_string(&vf).map_err(py_err)?)
    }

    fn post_value_flow(&mut self, value_flow_json: &str) -> PyResult<String> {
        let vf: sc::ValueFlow = serde_json::from_str(value_flow_json).map_err(py_err)?;
        let receipt = self.ledger.post(&vf).map_err(py_err)?;
        Ok(serde_json::to_string(&receipt).map_err(py_err)?)
    }

    fn close_window(&self, window_json: &str) -> PyResult<String> {
        let window: sc::WindowSpec = serde_json::from_str(window_json).map_err(py_err)?;
        let net = sc::net_positions(&window, self.ledger.entries()).map_err(py_err)?;
        let (root, _leaves) = sc::batch_and_proof(&window, &net).map_err(py_err)?;
        let batch = sc::SettlementBatch { window, net_positions: net, merkle_root: root };
        Ok(serde_json::to_string(&batch).map_err(py_err)?)
    }

    fn prove(&self, window_json: &str, index: usize) -> PyResult<String> {
        let window: sc::WindowSpec = serde_json::from_str(window_json).map_err(py_err)?;
        let net = sc::net_positions(&window, self.ledger.entries()).map_err(py_err)?;
        let proof = sc::make_proof(&window, &net, index).map_err(py_err)?;
        Ok(serde_json::to_string(&proof).map_err(py_err)?)
    }
}

#[pymodule]
fn hypercore(_py: Python<'_>, m: &PyModule) -> PyResult<()> {
    m.add("__version__", "0.1.0")?;
    m.add_class::<HypergraphBuilder>()?;
    m.add_class::<FrozenHypergraph>()?;
    m.add_class::<Engine>()?;
    m.add_class::<Settlement>()?;
    Ok(())
}
