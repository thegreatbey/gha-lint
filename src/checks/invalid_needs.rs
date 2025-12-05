use crate::diagnostics::{Diagnostic, DiagnosticLevel};
use crate::workflow::{iter_jobs, mapping_get, ParsedWorkflow};
use serde_yaml::Value;

//validates that any needs: references point to existing job ids
pub fn check(wf: &ParsedWorkflow) -> Vec<Diagnostic> {
	let mut diags = Vec::new();
	let Some(root) = &wf.yaml else { return diags };

	let Some(jobs) = iter_jobs(root) else {
		return diags;
	};
	let job_names: std::collections::HashSet<&str> = jobs.iter().map(|(n, _)| n.as_str()).collect();

	for (job_name, job) in jobs {
		let Some(needs) = mapping_get(job, "needs") else {
			continue;
		};
		match needs {
			Value::String(s) => {
				if !job_names.contains(s.as_str()) {
					diags.push(Diagnostic {
						level: DiagnosticLevel::Error,
						code: "ci::invalid-needs".to_string(),
						file: wf.file.clone(),
						line: None,
						message: format!("job '{}' needs unknown job '{}'", job_name, s),
						help: Some("ensure 'needs' references an existing job id".to_string()),
					});
				}
			}
			Value::Sequence(seq) => {
				for v in seq {
					if let Value::String(s) = v {
						if !job_names.contains(s.as_str()) {
							diags.push(Diagnostic {
								level: DiagnosticLevel::Error,
								code: "ci::invalid-needs".to_string(),
								file: wf.file.clone(),
								line: None,
								message: format!("job '{}' needs unknown job '{}'", job_name, s),
								help: Some("remove or fix the unknown job in 'needs'".to_string()),
							});
						}
					}
				}
			}
			_ => {
				diags.push(Diagnostic {
					level: DiagnosticLevel::Error,
					code: "ci::invalid-needs".to_string(),
					file: wf.file.clone(),
					line: None,
					message: format!("job '{}' has non-string 'needs' value", job_name),
					help: Some("use a string or list of strings for 'needs'".to_string()),
				});
			}
		}
	}

	diags
}
