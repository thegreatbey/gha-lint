use std::path::PathBuf;

use gha_lint::{run_analysis, DiagnosticLevel};

fn main() {
	//simple CLI: optional path argument, default to current directory
	let repo_root = std::env::args_os()
		.nth(1)
		.map(PathBuf::from)
		.unwrap_or_else(|| std::env::current_dir().expect("cwd"));

	let result = run_analysis(&repo_root);
	match result {
		Ok(diags) => {
			let mut has_error = false;
			for d in diags {
				if d.level == DiagnosticLevel::Error {
					has_error = true;
				}
				println!("{}", d.format_clippy());
				if let Some(help) = &d.help {
					println!("  help: {}", help);
				}
			}
			if has_error {
				std::process::exit(1);
			}
		}
		Err(err) => {
			eprintln!("error[ci::internal]: {}", err);
			std::process::exit(1);
		}
	}
}
