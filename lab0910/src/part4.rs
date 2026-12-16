#[derive(Debug, PartialEq, Eq)]
enum Instruction {
    Push(i64),
    Add,
    Subtract,
    Multiply,
    Duplicate,
    Swap,
    Drop,
}

fn parse_program(source: &str) -> Result<Vec<Instruction>, String> {
    source.split_whitespace()
        .map(|token| match token {
            "+" => Ok(Instruction::Add),
            "-" => Ok(Instruction::Subtract),
            "*" => Ok(Instruction::Multiply),
            "dup" => Ok(Instruction::Duplicate),
            "swap" => Ok(Instruction::Swap),
            "drop" => Ok(Instruction::Drop),
            _ => match token.parse::<i64>() {
                Ok(n) => Ok(Instruction::Push(n)),
                _ => Err(format!("invalid instruction: {token}")),
            }
        })
        .collect()
}

#[test]
fn test_parse_program() {
    assert_eq!(parse_program("12 3 + dup"), Ok(vec![
        Instruction::Push(12), Instruction::Push(3),
        Instruction::Add, Instruction::Duplicate,
    ]));

    assert_eq!(parse_program("+12 -3 + dup"), Ok(vec![
        Instruction::Push(12), Instruction::Push(-3),
        Instruction::Add, Instruction::Duplicate,
    ]));

    assert_eq!(parse_program(""), Ok(vec![]));

    assert_eq!(parse_program(" nani "), Err("invalid instruction: nani".to_string()));
}

fn execute(instructions: &[Instruction]) -> Result<Vec<i64>, String> {
    let mut stack: Vec<i64> = Vec::new();

    for instr in instructions {
        match instr {
            Instruction::Push(n) => stack.push(*n),
            Instruction::Add => {
                let b = stack.pop().ok_or("stack underflow")?;
                let a = stack.pop().ok_or("stack underflow")?;
                stack.push(a.checked_add(b).ok_or("arithmetic overflow")?);
            },
            Instruction::Subtract => {
                let b = stack.pop().ok_or("stack underflow")?;
                let a = stack.pop().ok_or("stack underflow")?;
                stack.push(a.checked_sub(b).ok_or("arithmetic overflow")?);
            },
            Instruction::Multiply => {
                let b = stack.pop().ok_or("stack underflow")?;
                let a = stack.pop().ok_or("stack underflow")?;
                stack.push(a.checked_mul(b).ok_or("arithmetic overflow")?);
            },
            Instruction::Duplicate => {
                let a = stack.pop().ok_or("stack underflow")?;
                stack.push(a);
                stack.push(a);
            },
            Instruction::Swap => {
                let b = stack.pop().ok_or("stack underflow")?;
                let a = stack.pop().ok_or("stack underflow")?;
                stack.push(b);
                stack.push(a);
            },
            Instruction::Drop => {
                stack.pop().ok_or("stack underflow")?;
            }
        }
    }

    Ok(stack)
}

#[test]
fn test_execute() {
    assert_eq!(execute(&[
        Instruction::Push(5), Instruction::Push(2), Instruction::Multiply,
        Instruction::Push(3), Instruction::Add,
    ]), Ok(vec![13]));
}

fn run_program(source: &str) -> Result<Vec<i64>, String> {
    let parsed = parse_program(source)?;
    execute(&parsed)
}

#[test]
fn test_run_program() {
    assert_eq!(run_program("3 4 + 2 *"), Ok(vec![14]));
    assert_eq!(run_program("2 3 dup * +"), Ok(vec![11]));
}

fn run_sessions(source: &str) -> Vec<Result<Vec<i64>, String>> {
    let mut ret = Vec::new();

    let sessions = source.lines()
                    .filter(|line| !line.trim().is_empty());
    
    for session in sessions {
        ret.push(run_program(session));
    }
    ret
}

#[test]
fn test_run_sessions() {
    assert_eq!(run_sessions("3 4 +\n8 5 -"), vec![Ok(vec![7]), Ok(vec![3])]);
}