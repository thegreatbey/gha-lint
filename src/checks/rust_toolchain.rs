use crate::diagnostics::{Diagnostic, DiagnosticLevel};
use crate::workflow::{as_str, iter_jobs, job_steps, ParsedWorkflow};

//detects use of cargo/rustc without a recognizable toolchain setup step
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
		let mut has_rust_setup = false;
		let mut uses_cargo = false;

		for step in steps {
			if let Some(uses_val) = super::utils::step_field(step, "uses") {
				if let Some(s) = as_str(uses_val) {
					//common setup actions; conservative list, v0 scope
					let s_lower = s.to_ascii_lowercase();
					if s_lower.contains("actions-rs/toolchain@")
						|| s_lower.contains("dtolnay/rust-toolchain@")
						|| s_lower.contains("setup-rust")
					{
						has_rust_setup = true;
					}
				}
			}
			if let Some(run_val) = super::utils::step_field(step, "run") {
				if let Some(script) = as_str(run_val) {
					let script_lower = script.to_ascii_lowercase();
					//simple signal that Rust tools are invoked
					if script_lower.contains("cargo ")
						|| script_lower.starts_with("cargo")
						|| script_lower.contains("rustc ")
						|| script_lower.starts_with("rustc")
					{
						uses_cargo = true;
					}
				}
			}
		}

		if uses_cargo && !has_rust_setup {
			diags.push(Diagnostic {
				level: DiagnosticLevel::Warning,
				code: "ci::rust-missing-toolchain".to_string(),
				file: wf.file.clone(),
				line: None,
				message: format!(
					"job '{}' runs Rust tools without a toolchain setup step",
					job_name
				),
				help: Some("add a Rust toolchain setup action before running cargo".to_string()),
			});
		}
	}

	diags
}
