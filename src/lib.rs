use std::path::Path;

mod checks;
mod diagnostics;
mod discovery;
mod workflow;

pub use diagnostics::{Diagnostic, DiagnosticLevel};

//library entrypoint used by CLI and potential embedding
pub fn run_analysis(repo_root: &Path) -> anyhow::Result<Vec<Diagnostic>> {
	//collect workflow files deterministically
	let workflow_files = discovery::discover_workflows(repo_root)?;

	//parse all workflows first
	let mut parsed = Vec::new();
	for wf_path in &workflow_files {
		match workflow::ParsedWorkflow::from_file(wf_path) {
			Ok(wf) => parsed.push(wf),
			Err(err) => {
				//yaml parse errors are surfaced as errors with the file path
				parsed.push(workflow::ParsedWorkflow::from_parse_error(
					wf_path.clone(),
					err,
				));
			}
		}
	}

	//run checks
	let mut diags: Vec<Diagnostic> = Vec::new();

	for wf in &parsed {
		diags.extend(checks::missing_on::check(wf));
		diags.extend(checks::missing_jobs::check(wf));
		diags.extend(checks::invalid_needs::check(wf));
		diags.extend(checks::invalid_uses::check(wf));
		diags.extend(checks::rust_toolchain::check(wf));
		diags.extend(checks::missing_checkout::check(wf));
		diags.extend(checks::working_directory::check(wf, repo_root));
		diags.extend(checks::file_references::check(wf, repo_root));
	}

	Ok(diags)
}
