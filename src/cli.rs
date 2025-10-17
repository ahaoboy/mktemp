use clap::Parser;

#[derive(Parser, Debug)]
#[command(name = "mktemp")]
#[command(version)]
#[command(about = "Create a temporary file or directory safely", long_about = None)]
pub struct CliArgs {
    /// Template for the temporary file/directory name
    pub template: Option<String>,

    /// Create a directory instead of a file
    #[arg(short = 'd', long = "directory")]
    pub directory: bool,

    /// Dry run - do not create anything, just print the name
    #[arg(short = 'u', long = "dry-run")]
    pub dry_run: bool,

    /// Quiet mode - suppress diagnostics
    #[arg(short = 'q', long = "quiet")]
    pub quiet: bool,

    /// Append SUFFIX to template
    #[arg(long = "suffix", value_name = "SUFFIX")]
    pub suffix: Option<String>,

    /// Interpret TEMPLATE relative to DIR (default: $TMPDIR or /tmp)
    #[arg(short = 'p', long = "tmpdir", value_name = "DIR", num_args = 0..=1, default_missing_value = "")]
    pub tmpdir: Option<String>,

    /// Interpret TEMPLATE as a single file name component relative to a directory
    #[arg(short = 't')]
    pub traditional: bool,
}

pub fn parse_args() -> CliArgs {
    CliArgs::parse()
}
