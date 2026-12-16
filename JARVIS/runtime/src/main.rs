use std::{env, fs, process};

#[derive(Debug, Clone, PartialEq)]
enum Value { Number(i64), Text(String) }

#[derive(Debug, PartialEq)]
enum Instruction {
    Let(String, Value),
    Add(String, String, String),
    Multiply(String, String, String),
    Print(String),
}

fn parse_value(s: &str) -> Result<Value, String> {
    let s = s.trim();
    if s.starts_with('"') && s.ends_with('"') && s.len() >= 2 {
        return Ok(Value::Text(s[1..s.len()-1].to_string()));
    }
    s.parse::<i64>().map(Value::Number)
        .map_err(|_| format!("invalid literal: {s}"))
}

fn parse_line(line: &str, line_no: usize) -> Result<Option<Instruction>, String> {
    let line = line.trim();
    if line.is_empty() || line.starts_with('#') { return Ok(None); }
    let parts: Vec<&str> = line.split_whitespace().collect();
    let err = || format!("line {line_no}: invalid instruction");
    match parts.as_slice() {
        ["let", name, "=", rest @ ..] if !rest.is_empty() => {
            let literal = line.split_once('=').ok_or_else(err)?.1.trim();
            Ok(Some(Instruction::Let((*name).into(), parse_value(literal)?)))
        }
        ["add", out, left, right] =>
            Ok(Some(Instruction::Add((*out).into(), (*left).into(), (*right).into()))),
        ["mul", out, left, right] =>
            Ok(Some(Instruction::Multiply((*out).into(), (*left).into(), (*right).into()))),
        ["print", name] => Ok(Some(Instruction::Print((*name).into()))),
        _ => Err(err()),
    }
}

fn execute(source: &str) -> Result<Vec<String>, String> {
    let mut memory: std::collections::HashMap<String, Value> = std::collections::HashMap::new();
    let mut output = Vec::new();
    for (i, line) in source.lines().enumerate() {
        if let Some(op) = parse_line(line, i + 1)? {
            match op {
                Instruction::Let(name, value) => { memory.insert(name, value); }
                Instruction::Add(out, a, b) => {
                    let x = memory.get(&a).ok_or_else(|| format!("unknown variable: {a}"))?;
                    let y = memory.get(&b).ok_or_else(|| format!("unknown variable: {b}"))?;
                    match (x, y) {
                        (Value::Number(x), Value::Number(y)) =>
                            { memory.insert(out, Value::Number(x.checked_add(*y).ok_or("integer overflow")?)); }
                        _ => return Err("add requires two numbers".into()),
                    }
                }
                Instruction::Multiply(out, a, b) => {
                    let x = memory.get(&a).ok_or_else(|| format!("unknown variable: {a}"))?;
                    let y = memory.get(&b).ok_or_else(|| format!("unknown variable: {b}"))?;
                    match (x, y) {
                        (Value::Number(x), Value::Number(y)) =>
                            { memory.insert(out, Value::Number(x.checked_mul(*y).ok_or("integer overflow")?)); }
                        _ => return Err("mul requires two numbers".into()),
                    }
                }
                Instruction::Print(name) => {
                    let value = memory.get(&name).ok_or_else(|| format!("unknown variable: {name}"))?;
                    output.push(match value {
                        Value::Number(n) => n.to_string(),
                        Value::Text(s) => s.clone(),
                    });
                }
            }
        }
    }
    Ok(output)
}

fn usage() {
    eprintln!("Jarvis native core 0.1\nUsage:\n  jarvis status\n  jarvis run <file.jvl>");
}

fn main() {
    let args: Vec<String> = env::args().collect();
    match args.get(1).map(String::as_str) {
        Some("status") => println!("JARVIS_CORE=0.1\nRUNTIME=native-rust\nJVL=0.1\nMODE=local"),
        Some("run") if args.len() == 3 => {
            let source = fs::read_to_string(&args[2]).unwrap_or_else(|e| {
                eprintln!("cannot read {}: {e}", args[2]); process::exit(2)
            });
            match execute(&source) {
                Ok(lines) => for line in lines { println!("{line}"); },
                Err(e) => { eprintln!("JVL error: {e}"); process::exit(1); }
            }
        }
        _ => { usage(); process::exit(2); }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn runs_basic_program() {
        let src = "let a = 6\nlet b = 7\nmul c a b\nprint c\nlet msg = \"Jarvis\"\nprint msg";
        assert_eq!(execute(src).unwrap(), vec!["42", "Jarvis"]);
    }
    #[test]
    fn rejects_unknown_variable() {
        assert!(execute("print missing").unwrap_err().contains("unknown variable"));
    }
    #[test]
    fn rejects_overflow() {
        let src = format!("let a = {}\nlet b = 2\nmul c a b", i64::MAX);
        assert!(execute(&src).unwrap_err().contains("overflow"));
    }
    #[test]
    fn ignores_comments_and_blank_lines() {
        assert_eq!(execute("# comment\n\nlet x = 9\nprint x").unwrap(), vec!["9"]);
    }
}
