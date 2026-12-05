//! Deterministic mock analysis receipt for policy-engineer inspection.
//!
//! Writes a compact JSON summary (not the full AnalysisResult) to a path or stdout.
//!
//! ```text
//! cargo run -p kairos-core --example mock_receipt -- artifacts/mock-receipt.json
//! cargo run -p kairos-core --example mock_receipt -- -
//! ```

use kairos_core::{AnalysisMode, AnalysisRequest, Kairos};
use serde_json::json;
use std::env;
use std::fs;
use std::io::{self, Write};
use std::path::Path;

#[tokio::main]
async fn main() {
    let out = env::args()
        .nth(1)
        .unwrap_or_else(|| "-".to_string());

    let text = include_str!("../../../examples/demo-text.md");
    let result = Kairos::mock()
        .analyze(AnalysisRequest {
            text: text.to_string(),
            gemini_api_key: None,
            gemini_model: None,
            document_id: Some("meridian-demo".to_string()),
            document_created_at: None,
            analysis_mode: AnalysisMode::Auto,
        })
        .await
        .expect("mock analysis should succeed without an API key");

    let receipt = json!({
        "demo": "kairos-mock",
        "document_id": "meridian-demo",
        "provider": result.metadata.provider,
        "model": result.metadata.model,
        "mode": result.metadata.mode,
        "schema_version": result.metadata.schema_version,
        "elapsed_ms": result.metadata.elapsed_ms,
        "input_chars": result.metadata.input_chars,
        "counts": {
            "dates": result.dates.len(),
            "events": result.events.len(),
            "actors": result.actors.len(),
            "commitments": result.commitments.len(),
            "frictions": result.frictions.len(),
            "episodes": result.episodes.len(),
            "relations": result.relations.len(),
            "hypotheses": result.hypotheses.len(),
            "graph_nodes": result.graph_summary.node_count,
            "graph_edges": result.graph_summary.edge_count,
            "warnings": result.diagnostics.warnings.len(),
            "non_trivial_relations": result.diagnostics.non_trivial_relations,
            "deadline_commitments": result.diagnostics.deadline_commitments,
            "high_intensity_friction": result.diagnostics.high_intensity_friction_count,
        },
        "advantage": "Preserves dated events, commitments, Allen relations, and friction without flattening the dossier into an undated summary.",
        "verify": "Inspect counts above; re-run with KAIROS_LLM=mock or this example. Mock mode needs no API key."
    });

    let body = serde_json::to_string_pretty(&receipt).expect("serialize receipt");
    if out == "-" {
        println!("{body}");
    } else {
        let path = Path::new(&out);
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                fs::create_dir_all(parent).expect("create receipt directory");
            }
        }
        fs::write(path, format!("{body}\n")).expect("write receipt");
        writeln!(io::stderr(), "Wrote mock receipt: {}", path.display()).ok();
        println!("{body}");
    }
}
