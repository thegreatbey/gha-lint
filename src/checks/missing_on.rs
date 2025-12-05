use crate::diagnostics::{Diagnostic, DiagnosticLevel};
use crate::workflow::{mapping_get, ParsedWorkflow};

//flags workflows that do not declare an on: trigger
pub fn check(wf: &ParsedWorkflow) -> Vec<Diagnostic> {
	let mut diags = Vec::new();

	if let Some(parse_err) = &wf.parse_error {
		diags.push(Diagnostic {
			level: DiagnosticLevel::Error,
			code: "ci::yaml-parse".to_string(),
			file: wf.file.clone(),
			line: None,
			message: format!("failed to parse YAML: {}", parse_err),
			help: Some("ensure the workflow file is valid YAML".to_string()),
		});
		return diags;
	}

	let Some(root) = &wf.yaml else { return diags };
	let has_on = mapping_get(root, "on").is_some();
	if !has_on {
		diags.push(Diagnostic {
			level: DiagnosticLevel::Error,
			code: "ci::missing-on".to_string(),
			file: wf.file.clone(),
			line: None,
			message: "workflow is missing the top-level 'on:' trigger".to_string(),
			help: Some("add an 'on:' block (push/pull_request/schedule/etc)".to_string()),
		});
	}
	diags
}
