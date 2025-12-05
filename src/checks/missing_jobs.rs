use crate::diagnostics::{Diagnostic, DiagnosticLevel};
use crate::workflow::{is_non_empty_mapping, mapping_get, ParsedWorkflow};

//flags workflows that have no jobs or an empty jobs map
pub fn check(wf: &ParsedWorkflow) -> Vec<Diagnostic> {
	let mut diags = Vec::new();
	let Some(root) = &wf.yaml else { return diags };

	match mapping_get(root, "jobs") {
		None => {
			diags.push(Diagnostic {
				level: DiagnosticLevel::Error,
				code: "ci::missing-jobs".to_string(),
				file: wf.file.clone(),
				line: None,
				message: "workflow is missing the top-level 'jobs:' map".to_string(),
				help: Some("add at least one job under 'jobs:'".to_string()),
			});
		}
		Some(v) if !is_non_empty_mapping(v) => {
			diags.push(Diagnostic {
				level: DiagnosticLevel::Error,
				code: "ci::missing-jobs".to_string(),
				file: wf.file.clone(),
				line: None,
				message: "'jobs:' exists but is empty".to_string(),
				help: Some("define at least one job under 'jobs:'".to_string()),
			});
		}
		_ => {}
	}
	diags
}
