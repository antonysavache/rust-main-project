use std::{env, fs, process};

use job_queue::import::{aggregate, parse_tasks};

fn main() {
    let mut args = env::args().skip(1);
    match (args.next(), args.next(), args.next()) {
        (Some(command), Some(path), None) if command == "preview" => preview(path.as_str()),
        (Some(path), None, None) if path != "preview" => summary(path.as_str()),
        _ => {
            eprintln!("Usage: job-queue [preview] <file>");
            process::exit(1);
        }
    }
}

fn summary(path: &str) {
    let raw_tasks = fs::read_to_string(path).expect("Failed to read a file");
    let (tasks, _) = parse_tasks(raw_tasks.as_str());
    let counts = aggregate(&tasks);

    println!("{:?}", counts.keys());
    for (kind, count) in &counts {
        println!("{kind:<16} {count}");
    }
}

fn preview(path: &str) {
    let raw_tasks = fs::read_to_string(path).expect("Failed to read a file");
    let (tasks, bad_lines) = parse_tasks(raw_tasks.as_str());
    let counts = aggregate(&tasks);

    for (line, reason) in &bad_lines {
        println!("line {line}: {reason}");
    }

    println!("total:  {}", tasks.len() + bad_lines.len());
    println!("valid:  {}", tasks.len());
    println!("errors: {}", bad_lines.len());
    for (kind, count) in &counts {
        println!("{kind:<20} {count}");
    }
}
