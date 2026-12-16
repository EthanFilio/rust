fn digit_sum(n: u32) -> u32 {
    n.to_string()
        .chars()
        .map(|c: char| c.to_digit(10).unwrap())
        .sum()
}

fn running_totals(values: &[i32]) -> Vec<i64> {
    values
        .iter()
        .scan(0_i64, |state, &x| {
            *state += i64::from(x);
            Some(*state)
        })
        .collect()
}

fn longest_run(values: &[i32]) -> usize {
    values.chunk_by(|x, y| x == y)
        .map(|run| run.len())
        .max()
        .unwrap_or(0)
}

#[test]
fn test_digit_sum() {
    assert_eq!(digit_sum(342), 9);
    assert_eq!(digit_sum(5726), 20);

    assert_eq!(digit_sum(0), 0);
    assert_eq!(digit_sum(9), 9);

    assert_eq!(digit_sum(10), 1);
    assert_eq!(digit_sum(99), 18);
    assert_eq!(digit_sum(1000), 1);

    assert_eq!(digit_sum(u32::MAX), 57);
}

#[test]
fn test_running_totals() {
    assert_eq!(running_totals(&[3, 2, 5]), vec![3, 5, 10]);
    assert_eq!(running_totals(&[4, -1, 6, 2]), vec![4, 3, 9, 11]);

    assert_eq!(running_totals(&[0]), vec![0]);
    assert_eq!(running_totals(&[0, 0, 0, 0]), vec![0, 0, 0, 0]);

    assert_eq!(running_totals(&[]), Vec::<i64>::new());

    let mut totals: Vec<i64> = running_totals(&vec![1_000_000; 10_000]);
    assert_eq!(totals.len(), 10_000);
    assert_eq!(totals.last(), Some(&10_000_000_000));

    totals = running_totals(&vec![-1_000_000; 10_000]);
    assert_eq!(totals.last(), Some(&-10_000_000_000));

    assert_eq!(running_totals(&[-5, 2, 3, 4]), vec![-5, -3, 0, 4]);
}

#[test]
fn test_longest_run() {
    assert_eq!(longest_run(&[4, 4, 1, 1, 1, 4]), 3);
    assert_eq!(longest_run(&[2, 3, 3, 5, 5, 5, 5, 8]), 4);

    assert_eq!(longest_run(&[]), 0);
    assert_eq!(longest_run(&[0]), 1);
    assert_eq!(longest_run(&[0, 1, 0]), 1);
    assert_eq!(longest_run(&[1, 0, 1, 0]), 1);
    assert_eq!(longest_run(&[1, 0, 0, 0]), 3);
    assert_eq!(longest_run(&[1, 0, 0, 1]), 2);
    assert_eq!(longest_run(&[0, 0, 0, 1]), 3);
    assert_eq!(longest_run(&[0, 0, 0, 0]), 4);

    assert_eq!(longest_run(&[-2, 2, -2]), 1);
    assert_eq!(longest_run(&[-3, -3, 3]), 2);

    assert_eq!(longest_run(&[5; 10_000]), 10_000);
}
