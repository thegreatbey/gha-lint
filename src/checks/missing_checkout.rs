use crate::diagnostics::{Diagnostic, DiagnosticLevel};
use crate::workflow::{as_str, iter_jobs, job_steps, ParsedWorkflow};

//warns when steps run commands but the job has no checkout step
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
		let mut has_checkout = false;
		let mut has_run = false;

		for step in steps {
			if let Some(uses_val) = super::utils::step_field(step, "uses") {
				if let Some(s) = as_str(uses_val) {
					//common checkout action id
					let s_lower = s.to_ascii_lowercase();
					if s_lower.starts_with("actions/checkout@") {
						has_checkout = true;
					}
				}
			}
			if let Some(run_val) = super::utils::step_field(step, "run") {
				if let Some(script) = as_str(run_val) {
					if !script.trim().is_empty() {
						has_run = true;
					}
				}
			}
		}

		if has_run && !has_checkout {
			diags.push(Diagnostic {
				level: DiagnosticLevel::Warning,
				code: "ci::missing-checkout".to_string(),
				file: wf.file.clone(),
				line: None,
				message: format!("job '{}' runs commands without a checkout step", job_name),
				help: Some("add 'uses: actions/checkout@v4' before running commands".to_string()),
			});
		}
	}

	diags
}
