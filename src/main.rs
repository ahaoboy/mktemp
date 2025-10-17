mod cli;
mod config;
mod creator;
mod error;
mod template;

use std::process;

fn main() {
    let exit_code = run();
    process::exit(exit_code);
}

fn run() -> i32 {
    // Parse CLI arguments
    let args = cli::parse_args();
    let quiet = args.quiet;

    // Build configuration
    let config = match config::build_config(args) {
        Ok(cfg) => cfg,
        Err(e) => {
            if !quiet {
                eprintln!("mktemp: {}", e);
            }
            return 1;
        }
    };

    // Parse and validate template
    let template = match template::Template::parse(&config.template, &config.suffix) {
        Ok(t) => t,
        Err(e) => {
            if !config.quiet {
                eprintln!("mktemp: {}", e);
            }
            return 1;
        }
    };

    // Determine create mode
    let mode = if config.is_directory {
        creator::CreateMode::Directory
    } else {
        creator::CreateMode::File
    };

    // Create temporary file/directory
    let path = match creator::create_temp(&config.base_dir, &template, mode, config.dry_run) {
        Ok(p) => p,
        Err(e) => {
            if !config.quiet {
                eprintln!("mktemp: {}", e);
            }
            return 1;
        }
    };

    // Print resulting path
    println!("{}", path.display());

    0
}
