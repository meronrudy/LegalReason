use crate::{dto::*, errors::*, meter::Meter, provenance::ProvBundle, FrozenGraph};
use sha2::{Digest, Sha256};
use std::time::Instant;
use tracing::{debug, info, instrument};

/// MVP reasoning stub:
/// - counts nodes/edges touched
/// - echoes a trivial "conclusion" based on claim
/// - generates provenance bundle
/// Parameters:
/// - `graph`: frozen graph to query
/// - `input`: claim JSON + options (jurisdiction, time bounds, max_steps)
/// - `meter`: per-request meter to increment deterministically
/// Returns: `ReasoningResult` with conclusions, explanation, and `provenance_bundle_id`.
/// Errors: `EngineError::{Validation, Unsupported, Internal, LicenseInvalid}`.
/// Replace with ASP/defeasible/argumentation integration later.
#[instrument(level = "debug", skip(graph, input, meter))]
pub fn run_reasoning(
    graph: &FrozenGraph,
    input: &ReasoningInput,
    meter: &mut Meter,
) -> EngineResult<ReasoningResult> {
    debug!("Starting reasoning process");
    let t0 = Instant::now();

    // Create a new provenance bundle for this reasoning run
    let mut prov_bundle = ProvBundle::new();
    
    // Add reasoning activity to provenance
    let activity_id = format!("reasoning-{}", chrono::Utc::now().timestamp_millis());
    prov_bundle.add_activity(
        activity_id.clone(),
        serde_json::json!({
            "type": "reasoning",
            "timestamp": chrono::Utc::now().to_rfc3339(),
            "input": input,
        }),
    );
    
    // Add system agent to provenance
    prov_bundle.add_agent(
        "system".to_string(),
        serde_json::json!({
            "type": "software",
            "version": env!("CARGO_PKG_VERSION"),
        }),
    );
    
    // Add relation between agent and activity
    prov_bundle.add_relation(serde_json::json!({
        "type": "wasAssociatedWith",
        "activity": activity_id,
        "agent": "system",
    }));

    // Increment meters
    meter.inc("hg.statements.node", graph.node_count() as u64);
    meter.inc("hg.statements.edge", graph.edge_count() as u64);
    meter.inc("hg.nodes.touched", graph.node_count() as u64);
    meter.inc("hg.edges.touched", graph.edge_count() as u64);

    // Deterministic pseudo "support path" count: hash of claim
    let mut hasher = Sha256::new();
    hasher.update(serde_json::to_vec(&input.claim).unwrap_or_default());
    let h = hasher.finalize();
    let support_paths = (h[0] as u64) % 5 + 1;
    meter.inc("hg.support.paths", support_paths);

    // Create conclusion entity in provenance
    let conclusion_id = format!("conclusion-{}", chrono::Utc::now().timestamp_millis());
    let conclusion = serde_json::json!({
        "type": "mvp_conclusion",
        "claim": input.claim,
        "jurisdiction": input.options.jurisdiction,
        "support_paths": support_paths,
    });
    
    prov_bundle.add_entity(
        conclusion_id.clone(),
        serde_json::json!({
            "type": "conclusion",
            "content": conclusion,
        }),
    );
    
    // Add relation between activity and conclusion
    prov_bundle.add_relation(serde_json::json!({
        "type": "wasGeneratedBy",
        "entity": conclusion_id,
        "activity": activity_id,
    }));

    // Compute bundle ID
    let provenance_bundle_id = prov_bundle.compute_bundle_id()?;
    
    // Set runtime in milliseconds
    let ms = t0.elapsed().as_millis() as u64;
    meter.set_timer_ms("hg.runtime.ms", ms);
    
    debug!(provenance_bundle_id, "Reasoning completed");

    Ok(ReasoningResult {
        conclusions: vec![conclusion],
        explanation: serde_json::json!({
            "note": "MVP reasoning stub. Replace with real solver + provenance proof graph.",
            "graph_stats": {"nodes": graph.node_count(), "edges": graph.edge_count()},
            "provenance": {
                "bundle_id": provenance_bundle_id,
                "entities": prov_bundle.entities.len(),
                "activities": prov_bundle.activities.len(),
                "agents": prov_bundle.agents.len(),
                "relations": prov_bundle.relations.len(),
            }
        }),
        provenance_bundle_id: Some(provenance_bundle_id),
    })
}

#[instrument(level = "debug", skip(result))]
pub fn export_analysis(result: ReasoningResult) -> ExportedAnalysis {
    let now = chrono::Utc::now().to_rfc3339();
    info!(api_version = "0.1.0", analysis_time = %now, "Exporting analysis");
    
    ExportedAnalysis {
        api_version: "0.1.0".to_string(),
        analysis_time: now,
        result,
    }
}
