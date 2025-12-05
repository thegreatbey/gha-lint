use std::fs;
use std::path::PathBuf;

use serde_yaml::Value;

#[derive(Clone, Debug)]
pub struct ParsedWorkflow {
	pub file: PathBuf,
	pub yaml: Option<Value>,
	pub parse_error: Option<String>,
}

impl ParsedWorkflow {
	//reads a workflow file and parses YAML into a generic Value
	pub fn from_file(path: &PathBuf) -> anyhow::Result<Self> {
		let content = fs::read_to_string(path)?;
		let yaml: Value = serde_yaml::from_str(&content)?;
		Ok(Self {
			file: path.clone(),
			yaml: Some(yaml),
			parse_error: None,
		})
	}

	pub fn from_parse_error(path: PathBuf, err: anyhow::Error) -> Self {
		Self {
			file: path,
			yaml: None,
			parse_error: Some(err.to_string()),
		}
	}
}

//helpers for structural queries against YAML
pub fn mapping_get<'a>(value: &'a Value, key: &str) -> Option<&'a Value> {
	match value {
		Value::Mapping(map) => {
			for (k, v) in map {
				if let Value::String(s) = k {
					if s == key {
						return Some(v);
					}
				}
			}
			None
		}
		_ => None,
	}
}

pub fn is_non_empty_mapping(value: &Value) -> bool {
	match value {
		Value::Mapping(map) => !map.is_empty(),
		_ => false,
	}
}

pub fn as_str(value: &Value) -> Option<&str> {
	match value {
		Value::String(s) => Some(s.as_str()),
		_ => None,
	}
}

pub fn iter_jobs<'a>(root: &'a Value) -> Option<Vec<(&'a String, &'a Value)>> {
	let jobs = mapping_get(root, "jobs")?;
	match jobs {
		Value::Mapping(map) => {
			let mut out = Vec::new();
			for (k, v) in map {
				if let Value::String(name) = k {
					out.push((name, v));
				}
			}
			Some(out)
		}
		_ => None,
	}
}

pub fn job_steps<'a>(job: &'a Value) -> Option<&'a Vec<Value>> {
	let steps = mapping_get(job, "steps")?;
	match steps {
		Value::Sequence(seq) => Some(seq),
		_ => None,
	}
}
