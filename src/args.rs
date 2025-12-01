use clap::{Args, Parser, Subcommand};

use crate::Status;

#[derive(Debug, Parser)]
#[clap(author, version, about)]
pub struct Cli {
    #[clap(subcommand)]
    pub action: Action,
}

#[derive(Debug, Subcommand)]
pub enum Action {
    /// Add new task
    Add(AddArgs),
    /// Update task description
    Update(UpdateArgs),
    /// Delete task
    Delete(DeleteArgs),
    /// Mark task as `in progress`
    MarkInProgress(MarkInProgressArgs),
    /// Mark task as `done`
    MarkDone(MarkDoneArgs),
    /// List tasks, optionally filtering by status
    List(ListArgs),
}

#[derive(Debug, Args)]
pub struct AddArgs {
    pub description: String,
}

#[derive(Debug, Args)]
pub struct UpdateArgs {
    pub task_id: u32,
    pub new_description: String,
}

#[derive(Debug, Args)]
pub struct DeleteArgs {
    pub task_id: u32,
}

#[derive(Debug, Args)]
pub struct MarkInProgressArgs {
    pub task_id: u32,
}

#[derive(Debug, Args)]
pub struct MarkDoneArgs {
    pub task_id: u32,
}

#[derive(Debug, Args)]
pub struct ListArgs {
    pub status_filter: Option<Status>,
}
