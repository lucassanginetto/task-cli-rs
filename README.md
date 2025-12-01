# task-cli-rs

This is a command-line task tracker. You can use it to manage your tasks and track which ones you need to do, which ones you're currently working on, and which ones you've done.

This project uses the Rust programming language, and is based on the [Task Tracker project on roadmap.sh](https://roadmap.sh/projects/task-tracker). Even though it's based on it, it doesn't follow it's requirement of not using any external libraries. It uses `clap` for CLI interface, `chrono` for datetime and `serde` for Json serialization and deserialization.

I've also previously implemented a [similar project using the Go programming language](https://github.com/lucassanginetto/task-cli).

# Installation

```
git clone https://github.com/lucassanginetto/task-cli-rs.git

cd task-cli-rs

cargo install --path .
```

# Usage

To add tasks you can run

```sh
task-cli add "First task"
task-cli add "Another task"
```

A `tasks.json` file will be created inside the current working directory, if it doesn't exist.

To list the tasks in the file, you can run

```sh
task-cli list
```

The previously created tasks will be shown, each with their number ID, description, status ("todo", "in-progress" or "done") and the creation and last update timestamps.

If you want to change the description of a task you can run

```sh
task-cli update 2 "Second task"
```

To delete a task you can run

```sh
task-cli delete 2
```

To mark a task as "in progress" and later as "done" you can run

```sh
task-cli mark-in-progress 1
task-cli mark-done 1
```

To list only tasks with a specific status you can run

```sh
task-cli list todo
task-cli list in-progress
task-cli list done
```
