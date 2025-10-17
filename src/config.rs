use crate::cli::CliArgs;
use crate::error::MktempError;
use std::env;
use std::path::{Path, PathBuf};

pub struct Config {
    pub template: String,
    pub base_dir: PathBuf,
    pub is_directory: bool,
    pub dry_run: bool,
    pub quiet: bool,
    pub suffix: String,
}

fn get_default_tmpdir() -> String {
    // Try TMPDIR first, then TEMP, then TMP, then platform-specific default
    env::var("TMPDIR")
        .or_else(|_| env::var("TEMP"))
        .or_else(|_| env::var("TMP"))
        .unwrap_or_else(|_| {
            if cfg!(windows) {
                env::var("USERPROFILE")
                    .map(|p| format!("{}\\AppData\\Local\\Temp", p))
                    .unwrap_or_else(|_| "C:\\Windows\\Temp".to_string())
            } else {
                "/tmp".to_string()
            }
        })
}

pub fn build_config(args: CliArgs) -> Result<Config, MktempError> {
    let suffix = args.suffix.unwrap_or_default();

    // Validate suffix doesn't contain slashes
    if suffix.contains('/') || suffix.contains('\\') {
        return Err(MktempError::InvalidSuffix(
            "suffix cannot contain path separators".to_string(),
        ));
    }

    let has_template = args.template.is_some();
    let is_traditional = args.traditional;

    // Determine template
    let template = args
        .template
        .unwrap_or_else(|| "tmp.XXXXXXXXXX".to_string());

    // Determine base directory and final template
    let (base_dir, final_template) = if let Some(tmpdir) = args.tmpdir {
        // --tmpdir option used
        let dir = if tmpdir.is_empty() {
            // --tmpdir without value, use $TMPDIR or platform default
            get_default_tmpdir().into()
        } else {
            // --tmpdir with value
            PathBuf::from(tmpdir)
        };

        // Validate template is not absolute when using --tmpdir
        if Path::new(&template).is_absolute() {
            return Err(MktempError::InvalidTemplate(
                "template must not be absolute when using --tmpdir".to_string(),
            ));
        }

        // Extract filename from template if it has path components
        let final_tmpl = Path::new(&template)
            .file_name()
            .map(|f| f.to_string_lossy().to_string())
            .unwrap_or(template);

        (dir, final_tmpl)
    } else if is_traditional {
        // -t option: use $TMPDIR or platform default
        let dir = get_default_tmpdir().into();

        // Extract filename from template if it has path components
        let final_tmpl = Path::new(&template)
            .file_name()
            .map(|f| f.to_string_lossy().to_string())
            .unwrap_or(template);

        (dir, final_tmpl)
    } else if !has_template {
        // No template and no tmpdir, implicit --tmpdir behavior
        let dir = get_default_tmpdir().into();
        (dir, template)
    } else {
        // Template provided without --tmpdir or -t
        let template_path = Path::new(&template);
        if template_path.is_absolute() {
            // Absolute template, use its parent as base_dir
            if let Some(parent) = template_path.parent() {
                if let Some(filename) = template_path.file_name() {
                    let final_tmpl = filename.to_string_lossy().to_string();
                    (parent.to_path_buf(), final_tmpl)
                } else {
                    return Err(MktempError::InvalidPath(
                        "invalid template path".to_string(),
                    ));
                }
            } else {
                return Err(MktempError::InvalidPath(
                    "invalid template path".to_string(),
                ));
            }
        } else if template_path.parent().is_some()
            && template_path.parent().unwrap() != Path::new("")
        {
            // Relative template with directory components
            if let Some(parent) = template_path.parent() {
                if let Some(filename) = template_path.file_name() {
                    let final_tmpl = filename.to_string_lossy().to_string();
                    (parent.to_path_buf(), final_tmpl)
                } else {
                    return Err(MktempError::InvalidPath(
                        "invalid template path".to_string(),
                    ));
                }
            } else {
                let dir = get_default_tmpdir().into();
                (dir, template)
            }
        } else {
            // Simple template without path, use current directory
            (PathBuf::from("."), template)
        }
    };

    Ok(Config {
        template: final_template,
        base_dir,
        is_directory: args.directory,
        dry_run: args.dry_run,
        quiet: args.quiet,
        suffix,
    })
}
