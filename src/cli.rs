use clap::{Parser, Subcommand, Args};

#[derive(Parser, Debug)]
#[command(name = "git-graph", version, about = "Visualize git branch history")]
pub struct Cli {
    #[command(subcommand)]
    pub command: Option<Commands>,

    #[arg(short, long, global = true, help = "Config file path")]
    pub config: Option<String>,

    #[arg(long, global = true, help = "Target repo path (default: CWD)")]
    pub repo: Option<String>,

    #[arg(short, long, global = true, action = clap::ArgAction::Count)]
    pub verbose: u8,
}

#[derive(Subcommand, Debug)]
pub enum Commands {
    /// Launch the GUI application
    Gui(GuiArgs),
    /// Headless monitoring mode
    Daemon(DaemonArgs),
    /// Manage tracked repositories
    #[command(subcommand)]
    Repo(RepoCommands),
    /// Branch operations and queries
    #[command(subcommand)]
    Branch(BranchCommands),
    /// Generate reports
    #[command(subcommand)]
    Report(ReportCommands),
    /// Manage git hooks for auto-refresh
    #[command(subcommand)]
    Hook(HookCommands),
    /// Manage application configuration
    #[command(subcommand)]
    Config(ConfigCommands),
}

// --- gui ---
#[derive(Args, Debug)]
pub struct GuiArgs {
    #[arg(long)]
    pub repo: Option<String>,
}

// --- daemon ---
#[derive(Args, Debug)]
pub struct DaemonArgs {}

// --- repo ---
#[derive(Subcommand, Debug)]
pub enum RepoCommands {
    /// Add a repository to tracking
    Add { path: String },
    /// Remove a repository from tracking
    Remove { path: String },
    /// List tracked repositories
    List {
        #[arg(long, help = "Output as JSON")]
        json: bool,
    },
}

// --- branch ---
#[derive(Subcommand, Debug)]
pub enum BranchCommands {
    /// List all branches
    List {},
    /// Show branch merge status and health
    Status {
        name: Option<String>,
        #[arg(long)]
        all: bool,
    },
    /// Show diff of branch against its base
    Diff {
        name: String,
        #[arg(long)]
        base: Option<String>,
    },
    /// Check if branch is fully merged (exit 0/1)
    Merged { name: String },
}

// --- report ---
#[derive(Subcommand, Debug)]
pub enum ReportCommands {
    /// Text summary: branch health, merge state
    Status {
        #[arg(long, help = "Output format: text, json, mermaid")]
        format: Option<String>,
        #[arg(long)]
        repo: Option<String>,
    },
    /// Visual graph output
    Graph {
        #[arg(long, help = "Output format: ascii, mermaid, json")]
        format: Option<String>,
        #[arg(long)]
        output: Option<String>,
        #[arg(long, help = "Collapse linear commits, focus on merge points")]
        compress: bool,
    },
}

// --- hook ---
#[derive(Subcommand, Debug)]
pub enum HookCommands {
    /// Install post-commit / post-merge hooks
    Install {},
    /// Remove installed hooks
    Remove {},
    /// Check if hooks are installed
    Status {},
}

// --- config ---
#[derive(Subcommand, Debug)]
pub enum ConfigCommands {
    /// Print config file path
    Path {},
    /// Open config file in $EDITOR
    Edit {},
    /// Show local overrides if any
    Local {},
}