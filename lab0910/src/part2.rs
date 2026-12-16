fn first_word(text: &str) -> Option<&str> {
    text.split_whitespace().next()
}

#[test]
fn test_first_word() {
    assert_eq!(first_word("hello world"), Some("hello"));
    assert_eq!(first_word("borrow this text"), Some("borrow"));

    assert_eq!(first_word(""), None);
    assert_eq!(first_word(" "), None);
    assert_eq!(first_word("   "), None);

    assert_eq!(first_word("  a "), Some("a"));
    assert_eq!(first_word("!"), Some("!"));
    assert_eq!(first_word("֎֎"), Some("֎֎"));

    assert_eq!(first_word("punctuation! test"), Some("punctuation!"));
    assert_eq!(first_word("punctuation , test"), Some("punctuation"));
}

fn initials(text: &str) -> String {
    text.split_whitespace()
        .fold(String::new(), |mut acc, word| {
            acc.push(word.chars().next().unwrap());
            acc
        })
}

#[test]
fn test_initials() {
    assert_eq!(initials("University of the Philippines"), "UotP");
    assert_eq!(initials("rust and KLang"), "raK");

    assert_eq!(initials(""), String::new());
    assert_eq!(initials("  "), String::new());

    assert_eq!(initials(" and "), "a");

    assert_eq!(initials(" !  ֎֎"), "!֎");
    assert_eq!(initials("(hello) well-known"), "(w");

    assert_eq!(initials("one\ttwo\nthree\u{3000}four"), "ottf");
}

fn word_lengths(text: &str) -> Vec<usize> {
    text.split_whitespace()
        .map(|word| word.chars().count())
        .collect()
}

#[test]
fn test_word_lengths() {
    assert_eq!(word_lengths("Rust is fun"), vec![4, 2, 3]);
    assert_eq!(word_lengths("learn by doing"), vec![5, 2, 5]);

    assert_eq!(word_lengths(""), Vec::<usize>::new());
    assert_eq!(word_lengths(" \t\n "), Vec::<usize>::new());

    assert_eq!(
        word_lengths("  a\tbb\n\nccc\u{3000}dddd "),
        vec![1, 2, 3, 4]
    );

    assert_eq!(word_lengths("don't stop! -"), vec![5, 5, 1]);

    assert_eq!(word_lengths("֎֎ ñandú"), vec![2, 5]);

    assert_eq!(word_lengths("e\u{301} \u{1F44D}\u{1F3FD}"), vec![2, 2]);

    assert_eq!(word_lengths("a\u{200B}b"), vec![3]);

    assert_eq!(word_lengths("aa b aa"), vec![2, 1, 2]);
}
