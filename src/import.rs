use std::collections::{BTreeMap, HashSet};
use std::fmt;

#[derive(Debug, PartialEq)]
pub struct TaskRow {
    pub kind: String,     // "send_email"
    pub priority: u8,     // 5
    pub max_attempts: u8, // 3
}

#[derive(Debug, PartialEq)]
pub enum LineError {
    FieldCount(usize),
    EmptyKind,
    BadPriority(String),
    BadMaxAttempts(String),
    Duplicate,
}

impl fmt::Display for LineError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            LineError::FieldCount(n) => write!(f, "expected 3 fields, got {n}"),
            LineError::EmptyKind => write!(f, "kind is empty"),
            LineError::BadPriority(value) => write!(f, "bad priority '{value}'"),
            LineError::BadMaxAttempts(value) => write!(f, "bad max attempts '{value}'"),
            LineError::Duplicate => write!(f, "duplicate"),
        }
    }
}

fn parse_positive(value: &str) -> Option<u8> {
    match value.parse() {
        Ok(n) if n > 0 => Some(n),
        _ => None,
    }
}

fn parse_fields(line: &str) -> Result<(&str, u8, u8), LineError> {
    let fields: Vec<&str> = line.split(',').map(str::trim).collect();
    if fields.len() != 3 {
        return Err(LineError::FieldCount(fields.len()));
    }
    let kind = fields[0];
    if kind.is_empty() {
        return Err(LineError::EmptyKind);
    }
    let Some(priority) = parse_positive(fields[1]) else {
        return Err(LineError::BadPriority(fields[1].to_owned()));
    };
    let Some(max_attempts) = parse_positive(fields[2]) else {
        return Err(LineError::BadMaxAttempts(fields[2].to_owned()));
    };
    Ok((kind, priority, max_attempts))
}

pub fn parse_line(line: &str) -> Result<TaskRow, LineError> {
    let (kind, priority, max_attempts) = parse_fields(line)?;
    Ok(TaskRow {
        kind: kind.to_owned(),
        priority,
        max_attempts,
    })
}

pub fn parse_tasks(text: &str) -> (Vec<TaskRow>, Vec<(usize, LineError)>) {
    let mut tasks = Vec::new();
    let mut bad_lines = Vec::new();
    // в файле нет id, поэтому дубликат = такая же строка целиком
    let mut seen = HashSet::new();
    for (index, line) in text.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let line_no = index + 1;
        match parse_fields(line) {
            Ok((kind, priority, max_attempts)) => {
                if seen.insert((kind, priority, max_attempts)) {
                    tasks.push(TaskRow {
                        kind: kind.to_owned(),
                        priority,
                        max_attempts,
                    });
                } else {
                    bad_lines.push((line_no, LineError::Duplicate));
                }
            }
            Err(reason) => bad_lines.push((line_no, reason)),
        }
    }
    (tasks, bad_lines)
}

pub fn aggregate(tasks: &[TaskRow]) -> BTreeMap<&str, u32> {
    let mut by_kind = BTreeMap::new();
    for task in tasks {
        *by_kind.entry(task.kind.as_str()).or_insert(0) += 1;
    }
    by_kind
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_good_line() {
        let task = parse_line(" email_send , 5 , 3").unwrap();
        assert_eq!(task.kind, "email_send");
        assert_eq!(task.priority, 5);
        assert_eq!(task.max_attempts, 3);
    }

    #[test]
    fn rejects_bad_lines() {
        let bad_priority = |v: &str| Err(LineError::BadPriority(v.to_owned()));
        assert_eq!(parse_line("generate_report,high,2"), bad_priority("high"));
        assert_eq!(parse_line("resize_image,2"), Err(LineError::FieldCount(2)));
        assert_eq!(
            parse_line("resize_image,2,3,4"),
            Err(LineError::FieldCount(4))
        );
        assert_eq!(parse_line(",5,3"), Err(LineError::EmptyKind));
        assert_eq!(parse_line("cleanup,0,1"), bad_priority("0"));
        assert_eq!(parse_line("cleanup,-1,1"), bad_priority("-1"));
        assert_eq!(parse_line("cleanup,256,1"), bad_priority("256"));
        assert_eq!(
            parse_line("webhook,7,many"),
            Err(LineError::BadMaxAttempts("many".to_owned()))
        );
    }

    #[test]
    fn error_messages() {
        assert_eq!(
            LineError::FieldCount(2).to_string(),
            "expected 3 fields, got 2"
        );
        assert_eq!(
            LineError::BadPriority("x".to_owned()).to_string(),
            "bad priority 'x'"
        );
        assert_eq!(LineError::Duplicate.to_string(), "duplicate");
    }

    #[test]
    fn skips_duplicates_and_keeps_line_numbers() {
        let text = "a,1,1\n\na,1,1\nb,2,2\nbroken\n";
        let (tasks, bad_lines) = parse_tasks(text);
        assert_eq!(tasks.len(), 2);
        assert_eq!(bad_lines.len(), 2);
        assert_eq!(bad_lines[0], (3, LineError::Duplicate));
        assert_eq!(bad_lines[1], (5, LineError::FieldCount(1)));
    }

    #[test]
    fn counts_by_kind() {
        let (tasks, _) = parse_tasks("a,1,1\nb,1,1\na,2,1\n");
        let counts = aggregate(&tasks);
        assert_eq!(counts["a"], 2);
        assert_eq!(counts["b"], 1);
    }

    #[test]
    fn tasks_usable_after_aggregate() {
        let (tasks, _) = parse_tasks("a,1,1\nb,1,1\na,2,1\n");

        let counts = aggregate(&tasks);
        assert_eq!(counts["a"], 2);

        assert_eq!(tasks.len(), 3);
        assert_eq!(tasks[0].kind, "a");
        let max_priority = tasks.iter().map(|t| t.priority).max();
        assert_eq!(max_priority, Some(2));

        assert_eq!(aggregate(&tasks), counts);
    }
}
