mod commands;
mod errors;
mod output;

use clap::{Parser, Subcommand};
use std::process;
use std::sync::LazyLock;

static VERSION: LazyLock<String> = LazyLock::new(|| {
    format!(
        "{} (Typst {})",
        env!("CARGO_PKG_VERSION"),
        quillmark::typst_version()
    )
});

/// The engine's own command line: `render` and `check`, in the grammar
/// quillkit shares. Every other verb is quillkit's.
#[derive(Parser)]
#[command(name = "quillmark")]
#[command(about = "Render and check Quillmark quills and documents", long_about = None)]
#[command(version = VERSION.as_str())]
#[command(after_help = "quillkit carries every other verb: npx quillkit --help")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Render a quill's example, its blank form, or a Markdown document
    Render(commands::render::RenderArgs),

    /// Check a quill, or documents against a quill's schema
    Check(commands::check::CheckArgs),
}

/// The verbs this binary no longer carries, each with where it went.
const GONE: &[(&str, &str)] = &[
    ("validate", "quillmark check <quill>"),
    ("info", "npx quillkit schema <quill>"),
    ("schema", "npx quillkit schema <quill>"),
    ("pack", "npx quillkit pack <quill>"),
    ("workspace", "npx quillkit export <quill>"),
];

fn main() {
    let argv: Vec<String> = std::env::args().collect();
    if let Some((verb, instead)) = argv
        .get(1)
        .and_then(|verb| GONE.iter().find(|(gone, _)| gone == verb))
    {
        eprintln!("[ERROR] quillmark {verb} is gone: {instead}");
        process::exit(2);
    }
    let json = argv.iter().any(|arg| arg == "--json");
    let cli = Cli::parse();

    let result = match cli.command {
        Commands::Render(args) => commands::render::execute(args),
        Commands::Check(args) => commands::check::execute(args),
    };

    if let Err(e) = result {
        if json && !matches!(e, errors::CliError::Reported) {
            output::print_report(&quillmark::Report {
                ok: false,
                diagnostics: e
                    .diagnostics()
                    .iter()
                    .map(quillmark::ReportDiagnostic::from)
                    .collect(),
                ..quillmark::Report::default()
            });
        } else {
            errors::print_cli_error(&e);
        }
        process::exit(e.exit_code());
    }
}
