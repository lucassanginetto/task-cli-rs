mod args;

use std::{
    fs::File,
    io::{Error as IoError, Read, Write},
};

use chrono::{DateTime, Utc};
use clap::Parser;
use serde::{Deserialize, Serialize};

use args::{Action, Cli};

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, clap::ValueEnum)]
#[serde(rename_all = "kebab-case")]
enum Status {
    Todo,
    InProgress,
    Done,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Task {
    id: u32,
    description: String,
    status: Status,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct TaskTracker {
    next_id: u32,
    tasks: Vec<Task>,
}
impl TaskTracker {
    fn new() -> Self {
        Self {
            next_id: 1,
            tasks: vec![],
        }
    }

    fn load() -> Result<Self, IoError> {
        let mut file = File::open("tasks.json")?;
        let mut contents = String::new();
        file.read_to_string(&mut contents).unwrap();
        Ok(serde_json::from_str::<Self>(&contents).unwrap())
    }

    fn save(&self) {
        let contents = serde_json::to_string(&self).unwrap();
        File::create("tasks.json")
            .unwrap()
            .write_all(&contents.into_bytes())
            .unwrap()
    }

    fn add(&mut self, description: String) {
        self.tasks.push({
            let now = chrono::Utc::now();
            Task {
                id: self.next_id,
                description,
                status: Status::Todo,
                created_at: now,
                updated_at: now,
            }
        });
        self.next_id += 1
    }

    fn update(&mut self, task_id: u32, new_description: String) {
        let task = self
            .tasks
            .iter_mut()
            .find(|task| task.id == task_id)
            .unwrap();
        task.description = new_description;
        task.updated_at = chrono::Utc::now();
    }

    fn delete(&mut self, task_id: u32) {
        self.tasks.remove(
            self.tasks
                .iter()
                .position(|task| task.id == task_id)
                .unwrap(),
        );
    }

    fn mark(&mut self, task_id: u32, status: Status) {
        let task = self
            .tasks
            .iter_mut()
            .find(|task| task.id == task_id)
            .unwrap();
        task.status = status;
        task.updated_at = chrono::Utc::now();
    }

    fn list(&self, filter: Option<Status>) {
        let tasks: Vec<&Task> = match filter {
            Some(status) => self
                .tasks
                .iter()
                .filter(|task| task.status == status)
                .collect(),
            None => self.tasks.iter().filter(|_| true).collect(),
        };
        println!("");
        for task in tasks {
            println!("Task {}: {}", task.id, task.description);
            println!("Status: {:?}", task.status);
            println!("Created at: {}", task.created_at);
            println!("Updated at: {}", task.updated_at);
            println!("");
        }
    }
}

fn main() {
    let cli = Cli::parse();

    match cli.action {
        Action::Add(args) => {
            let mut task_tracker = match TaskTracker::load() {
                Ok(task_tracker) => task_tracker,
                Err(_) => TaskTracker::new(),
            };
            task_tracker.add(args.description);
            task_tracker.save();
        }
        Action::Update(args) => {
            let mut task_tracker = TaskTracker::load().unwrap();
            task_tracker.update(args.task_id, args.new_description);
            task_tracker.save();
        }
        Action::Delete(args) => {
            let mut task_tracker = TaskTracker::load().unwrap();
            task_tracker.delete(args.task_id);
            task_tracker.save();
        }
        Action::MarkInProgress(args) => {
            let mut task_tracker = TaskTracker::load().unwrap();
            task_tracker.mark(args.task_id, Status::InProgress);
            task_tracker.save();
        }
        Action::MarkDone(args) => {
            let mut task_tracker = TaskTracker::load().unwrap();
            task_tracker.mark(args.task_id, Status::Done);
            task_tracker.save();
        }
        Action::List(args) => {
            let task_tracker = TaskTracker::load().unwrap();
            task_tracker.list(args.status_filter);
        }
    }
}
