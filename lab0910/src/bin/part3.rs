use std::io::{self, Read};

fn parse_scores(text: &str) -> Result<Vec<u32>, String> {
    text.split_whitespace()
        .map(|num: &str| match num.parse::<u32>() {
            Ok(n) if n <= 100 && num.chars().all(|c| c.is_ascii_digit()) => Ok(n),
            _ => Err(format!("invalid score: {num}")),
        })
        .collect()
}

#[test]
fn test_parse_scores() {
    assert_eq!(parse_scores("20 75 90"), Ok(vec![20, 75, 90]));
    assert_eq!(parse_scores("45 60 85 70"), Ok(vec![45, 60, 85, 70]));

    assert_eq!(parse_scores(""), Ok(vec![]));
    assert_eq!(parse_scores(" \t\n "), Ok(vec![]));
    assert_eq!(parse_scores("0 100"), Ok(vec![0, 100]));
    assert_eq!(parse_scores("007 000 0100"), Ok(vec![7, 0, 100]));
    assert_eq!(
        parse_scores(" 90\t20\n\n90\u{3000}5 "),
        Ok(vec![90, 20, 90, 5])
    );

    let bad_tokens = [
        "101",
        "0101",
        "4294967296",
        "99999999999999999999",
        "+50",
        "-5",
        "-0",
        "4.5",
        "abc",
        "50abc",
        "50,",
        "５０",
    ];

    for bad in bad_tokens {
        assert_eq!(parse_scores(bad), Err(format!("invalid score: {bad}")));
    }

    assert_eq!(
        parse_scores("50 abc 70 101"),
        Err("invalid score: abc".to_string())
    );

    assert_eq!(
        parse_scores("50 60 00101"),
        Err("invalid score: 00101".to_string())
    );
}

#[derive(Debug, PartialEq, Eq)]
struct Summary {
    count: usize,
    minimum: u32,
    maximum: u32,
    total: u64,
}

fn summarize(scores: &[u32]) -> Option<Summary> {
    Some(Summary {
        count: scores.len(),
        minimum: *scores.iter().min()?,
        maximum: *scores.iter().max()?,
        total: scores.iter().map(|&x| u64::from(x)).sum(),
    })
}

#[test]
fn test_summarize() {
    assert_eq!(
        summarize(&[72, 85, 64]),
        Some(Summary {
            count: 3,
            minimum: 64,
            maximum: 85,
            total: 221,
        })
    );

    assert_eq!(summarize(&[]), None);

    assert_eq!(
        summarize(&[7]),
        Some(Summary {
            count: 1,
            minimum: 7,
            maximum: 7,
            total: 7,
        })
    );

    assert_eq!(
        summarize(&[0, 0]),
        Some(Summary {
            count: 2,
            minimum: 0,
            maximum: 0,
            total: 0,
        })
    );

    assert_eq!(
        summarize(&[100; 10_000]),
        Some(Summary {
            count: 10_000,
            minimum: 100,
            maximum: 100,
            total: 1_000_000,
        })
    );
}

fn score_report(text: &str) -> Result<String, String> {
    let scores = parse_scores(text)?;

    match summarize(&scores) {
        None => Ok("no scores".to_string()),
        Some(summary) => Ok(format!(
            "count={} min={} max={} total={}",
            summary.count, summary.minimum, summary.maximum, summary.total
        )),
    }
}

#[test]
fn test_score_report() {
    assert_eq!(
        score_report("72 85 64"),
        Ok(String::from("count=3 min=64 max=85 total=221"))
    );

    assert_eq!(
        score_report(""),
        Ok(String::from("no scores"))
    );

    assert_eq!(
        score_report("     "),
        Ok(String::from("no scores"))
    );

    assert_eq!(
        score_report("50 abc 70 101"),
        Err("invalid score: abc".to_string())
    );
}

fn main() {
    let mut buffer = String::new();
    io::stdin().read_to_string(&mut buffer).unwrap();

    match score_report(&buffer) {
        Ok(report) => println!("{report}"),
        Err(message) => println!("Error: {message}"),
    }
}
