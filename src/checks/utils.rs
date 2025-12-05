use serde_yaml::Value;

//extracts a field from a step mapping
pub fn step_field<'a>(step: &'a Value, key: &str) -> Option<&'a Value> {
	match step {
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
