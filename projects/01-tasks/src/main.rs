use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Parser, Subcommand};

use tasks::store::display_order;
use tasks::{Date, NewTask, Priority, Store, StoreError, Task};

/// A to-do list for your terminal. Everything lives in one JSON file.
#[derive(Parser)]
#[command(version, about)]
struct Cli {
    /// Task file to use [default: ~/.tasks.json]
    #[arg(long, short, global = true, env = "TASKS_FILE")]
    file: Option<PathBuf>,

    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Add a new task
    Add {
        /// What needs doing
        #[arg(required = true, num_args = 1..)]
        title: Vec<String>,
        /// low, medium or high
        #[arg(long, short, default_value_t = Priority::Medium)]
        priority: Priority,
        /// Due date as YYYY-MM-DD
        #[arg(long, short)]
        due: Option<Date>,
        /// Tag the task (repeatable): -t college -t dbms
        #[arg(long = "tag", short = 't')]
        tags: Vec<String>,
    },
    /// Show tasks (unfinished ones by default)
    #[command(alias = "ls")]
    List {
        /// Include finished tasks
        #[arg(long, short)]
        all: bool,
        /// Only tasks with this tag
        #[arg(long, short)]
        tag: Option<String>,
        /// Only tasks with this priority
        #[arg(long, short)]
        priority: Option<Priority>,
    },
    /// Mark a task as finished
    Done { id: u32 },
    /// Mark a finished task as not finished
    Undo { id: u32 },
    /// Delete a task
    #[command(alias = "remove")]
    Rm { id: u32 },
    /// Delete all finished tasks
    Clear,
    /// Summary counts
    Stats,
}

fn default_path() -> PathBuf {
    std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map_or_else(|| PathBuf::from("tasks.json"), |home| PathBuf::from(home).join(".tasks.json"))
}

fn print_table(tasks: &[&Task], today: Date) {
    if tasks.is_empty() {
        println!("Nothing to do. Enjoy it.");
        return;
    }
    let title_width = tasks.iter().map(|t| t.title.chars().count()).max().unwrap_or(5).max(5);
    println!("{:>3}  {:<4} {:<8} {:<11} {:<title_width$}  TAGS", "ID", "", "PRIORITY", "DUE", "TITLE");
    for t in tasks {
        let check = if t.done { "[x]" } else { "[ ]" };
        let due = match t.due {
            Some(d) if t.is_overdue(today) => format!("{d}!"),
            Some(d) => d.to_string(),
            None => "-".to_string(),
        };
        let tags: Vec<String> = t.tags.iter().map(|tag| format!("#{tag}")).collect();
        let line = format!(
            "{:>3}  {check:<4} {:<8} {due:<11} {:<title_width$}  {}",
            t.id,
            t.priority,
            t.title,
            tags.join(" ")
        );
        println!("{}", line.trim_end());
    }
}

fn run(cli: Cli) -> Result<(), StoreError> {
    let today = Date::today();
    let mut store = Store::open(cli.file.unwrap_or_else(default_path))?;

    match cli.command {
        Command::Add { title, priority, due, tags } => {
            let task = store.add(NewTask { title: title.join(" "), priority, due, tags }, today)?;
            println!("Added #{}: {}", task.id, task.title);
            store.save()?;
        }
        Command::List { all, tag, priority } => {
            let mut shown: Vec<&Task> = store
                .tasks()
                .iter()
                .filter(|t| all || !t.done)
                .filter(|t| tag.as_deref().is_none_or(|tag| t.has_tag(tag)))
                .filter(|t| priority.is_none_or(|p| t.priority == p))
                .collect();
            shown.sort_by(|a, b| display_order(a, b));
            print_table(&shown, today);
        }
        Command::Done { id } => {
            println!("Done #{id}: {}", store.set_done(id, true)?.title);
            store.save()?;
        }
        Command::Undo { id } => {
            println!("Reopened #{id}: {}", store.set_done(id, false)?.title);
            store.save()?;
        }
        Command::Rm { id } => {
            println!("Removed #{id}: {}", store.remove(id)?.title);
            store.save()?;
        }
        Command::Clear => {
            let n = store.clear_done();
            println!("Cleared {n} finished task{}", if n == 1 { "" } else { "s" });
            store.save()?;
        }
        Command::Stats => {
            let all = store.tasks();
            let done = all.iter().filter(|t| t.done).count();
            let overdue = all.iter().filter(|t| t.is_overdue(today)).count();
            println!("{} tasks: {done} done, {} open, {overdue} overdue", all.len(), all.len() - done);
            for p in [Priority::High, Priority::Medium, Priority::Low] {
                let open = all.iter().filter(|t| !t.done && t.priority == p).count();
                println!("  {p:<7} {open} open");
            }
            println!("file: {}", store.path().display());
        }
    }
    Ok(())
}

fn main() -> ExitCode {
    match run(Cli::parse()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}
