use std::path::{Path, PathBuf};
use walkdir::WalkDir;

//searches .github/workflows for .yml/.yaml files
pub fn discover_workflows(repo_root: &Path) -> anyhow::Result<Vec<PathBuf>> {
	let base = repo_root.join(".github").join("workflows");
	let mut files = Vec::new();
	if !base.exists() {
		return Ok(files);
	}
	for entry in WalkDir::new(&base).follow_links(false) {
		let entry = match entry {
			Ok(e) => e,
			Err(e) => {
				//skip unreadable entries
				eprintln!("note[ci::io]: skipped entry: {}", e);
				continue;
			}
		};
		if !entry.file_type().is_file() {
			continue;
		}
		let path = entry.into_path();
		let is_yaml = path
			.extension()
			.and_then(|s| s.to_str())
			.map(|s| s.eq_ignore_ascii_case("yml") || s.eq_ignore_ascii_case("yaml"))
			.unwrap_or(false);
		if is_yaml {
			files.push(path);
		}
	}
	files.sort();
	Ok(files)
}
