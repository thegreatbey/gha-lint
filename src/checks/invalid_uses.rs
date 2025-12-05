use once_cell::sync::Lazy;
use regex::Regex;

use crate::diagnostics::{Diagnostic, DiagnosticLevel};
use crate::workflow::{as_str, iter_jobs, job_steps, ParsedWorkflow};

static ACTION_USES_RE: Lazy<Regex> = Lazy::new(|| {
	//owner/repo@ref OR docker://image OR ./local/path
	Regex::new(r"^(?:(?:[\w\-]+\/[\w\-]+@.+)|(?:docker://.+)|(?:\./.+))$").unwrap()
});

//simple structural validation of 'uses:' values in steps
pub fn check(wf: &ParsedWorkflow) -> Vec<Diagnostic> {
	let mut diags = Vec::new();
	let Some(root) = &wf.yaml else { return diags };

	let Some(jobs) = iter_jobs(root) else {
		return diags;
	};
	for (job_name, job) in jobs {
		let Some(steps) = job_steps(job) else {
			continue;
		};
		for step in steps {
			if let Some(uses_val) = super::utils::step_field(step, "uses") {
				if let Some(s) = as_str(uses_val) {
					if !ACTION_USES_RE.is_match(s) {
						diags.push(Diagnostic {
							level: DiagnosticLevel::Error,
							code: "ci::invalid-uses".to_string(),
							file: wf.file.clone(),
							line: None,
							message: format!(
								"job '{}' has step with invalid 'uses: {}'",
								job_name, s
							),
							help: Some(
								"use 'owner/repo@ref', 'docker://image', or './local-path'"
									.to_string(),
							),
						});
					}
				} else {
					diags.push(Diagnostic {
						level: DiagnosticLevel::Error,
						code: "ci::invalid-uses".to_string(),
						file: wf.file.clone(),
						line: None,
						message: format!("job '{}' has non-string 'uses' value", job_name),
						help: Some("set 'uses' to a string".to_string()),
					});
				}
			}
		}
	}
	diags
}
