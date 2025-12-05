use std::path::Path;

use crate::diagnostics::{Diagnostic, DiagnosticLevel};
use crate::workflow::{as_str, iter_jobs, job_steps, ParsedWorkflow};

//validates that any 'working-directory' set in a step exists in the repo
pub fn check(wf: &ParsedWorkflow, repo_root: &Path) -> Vec<Diagnostic> {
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
			if let Some(wd_val) = super::utils::step_field(step, "working-directory") {
				if let Some(dir) = as_str(wd_val) {
					let path = repo_root.join(dir);
					if !path.exists() || !path.is_dir() {
						diags.push(Diagnostic {
							level: DiagnosticLevel::Error,
							code: "ci::invalid-working-directory".to_string(),
							file: wf.file.clone(),
							line: None,
							message: format!(
								"job '{}' step has non-existent working-directory '{}'",
								job_name, dir
							),
							help: Some(
								"create the directory or update 'working-directory'".to_string(),
							),
						});
					}
				} else {
					diags.push(Diagnostic {
						level: DiagnosticLevel::Error,
						code: "ci::invalid-working-directory".to_string(),
						file: wf.file.clone(),
						line: None,
						message: format!(
							"job '{}' step has non-string working-directory",
							job_name
						),
						help: Some("set 'working-directory' to a relative path string".to_string()),
					});
				}
			}
		}
	}

	diags
}
