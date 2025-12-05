use std::path::Path;

use crate::diagnostics::{Diagnostic, DiagnosticLevel};
use crate::workflow::{as_str, iter_jobs, job_steps, ParsedWorkflow};

//checks that local action 'uses: ./path' exists and basic run-file calls exist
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
			//validate local action path
			if let Some(uses_val) = super::utils::step_field(step, "uses") {
				if let Some(s) = as_str(uses_val) {
					if let Some(rest) = s.strip_prefix("./") {
						let action_dir = repo_root.join(rest);
						let action_yaml = action_dir.join("action.yml");
						let action_yaml2 = action_dir.join("action.yaml");
						if !(action_dir.exists()
							&& action_dir.is_dir()
							&& (action_yaml.exists() || action_yaml2.exists()))
						{
							diags.push(Diagnostic {
								level: DiagnosticLevel::Error,
								code: "ci::missing-local-action".to_string(),
								file: wf.file.clone(),
								line: None,
								message: format!(
									"job '{}' uses local action './{}' that is missing",
									job_name, rest
								),
								help: Some(
									"ensure the directory exists and contains action.yml"
										.to_string(),
								),
							});
						}
					}
				}
			}

			//basic detection of script file invocations in 'run:'
			if let Some(run_val) = super::utils::step_field(step, "run") {
				if let Some(script) = as_str(run_val) {
					let trimmed = script.trim();
					//very conservative signals
					// - starts with ./path
					// - 'bash path' or 'sh path' or 'pwsh path'
					let tokens: Vec<&str> = trimmed.split_whitespace().collect();
					let mut candidates: Vec<&str> = Vec::new();
					if let Some(first) = tokens.first().copied() {
						if first.starts_with("./") {
							candidates.push(first);
						}
					}
					if tokens.len() >= 2 {
						let cmd = tokens[0].to_ascii_lowercase();
						let arg = tokens[1];
						if (cmd == "bash" || cmd == "sh" || cmd == "pwsh" || cmd == "powershell")
							&& (arg.starts_with("./") || arg.contains('/') || arg.contains('\\'))
						{
							candidates.push(arg);
						}
					}
					for cand in candidates {
						//normalize windows-style separators in YAML to repo paths
						let cand_norm = cand.replace('\\', "/");
						let relative = cand_norm.strip_prefix("./").unwrap_or(&cand_norm);
						let path = repo_root.join(relative);
						if !path.exists() {
							diags.push(Diagnostic {
								level: DiagnosticLevel::Error,
								code: "ci::missing-file".to_string(),
								file: wf.file.clone(),
								line: None,
								message: format!(
									"job '{}' references missing file '{}'",
									job_name, cand
								),
								help: Some(
									"add the file to the repository or update the path".to_string(),
								),
							});
						}
					}
				}
			}
		}
	}

	diags
}
