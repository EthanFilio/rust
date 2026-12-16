fn digit_sum(n: u32) -> u32 {
    n.to_string()
        .chars()
        .map(|c: char| c.to_digit(10).unwrap())
        .sum()
}

fn running_totals(values: &[i32]) -> Vec<i64> {
    values.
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
