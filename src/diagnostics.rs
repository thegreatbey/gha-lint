use std::fmt::Write;
use std::path::PathBuf;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DiagnosticLevel {
	Error,
	Warning,
	Info,
}

#[derive(Clone, Debug)]
pub struct Diagnostic {
	pub level: DiagnosticLevel,
	pub code: String,
	pub file: PathBuf,
	pub line: Option<usize>,
	pub message: String,
	pub help: Option<String>,
}

impl Diagnostic {
	//clippy-style formatting
	pub fn format_clippy(&self) -> String {
		let mut out = String::new();
		let level = match self.level {
			DiagnosticLevel::Error => "error",
			DiagnosticLevel::Warning => "warning",
			DiagnosticLevel::Info => "note",
		};
		let _ = write!(out, "{}[{}]: ", level, self.code);
		let _ = write!(out, "{}", self.message);
		let _ = write!(out, " (file: {}", self.file.to_string_lossy());
		if let Some(line) = self.line {
			let _ = write!(out, ", line: {}", line);
		}
		let _ = write!(out, ")");
		out
	}
}
