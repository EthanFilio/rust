#[derive(Debug, PartialEq, Eq)]
enum List<T> {
    Nil,
    Cons(T, Box<List<T>>),
}

#[test]
fn test_list_representation() {
    let values = List::Cons(10, Box::new(List::Cons(20, Box::new(List::Nil))));
    match values {
        List::Cons(first, tail) => {
            assert_eq!(first, 10);
            assert_eq!(*tail, List::Cons(20, Box::new(List::Nil)));
        }
        List::Nil => panic!("expected a nonempty list"),
    }
}

fn list_len<T>(values: &List<T>) -> usize {
    let mut size = 0;
    let mut curr = values;

    while let List::Cons(_, next) = curr {
        size += 1;
        curr = next;
    }
    size
}

#[test]
fn test_list_len() {
    let values = List::Cons(String::from("one"), Box::new(List::Cons(
        String::from("two"), Box::new(List::Nil),
    )));
    assert_eq!(list_len(&values), 2);
}

fn list_front<T>(values: &List<T>) -> Option<&T> {
    match values {
        List::Nil => None,
        List::Cons(x, _) => Some(x),
    }
}

#[test]
fn test_list_front() {
    let values = List::Cons(String::from("hello"), Box::new(List::Cons(
        String::from("world"), Box::new(List::Nil),
    )));
    assert_eq!(list_front(&values).map(|s| s.as_str()), Some("hello"));
}

fn list_prepend<T>(values: List<T>, value: T) -> List<T> {
    List::Cons(value, Box::new(values))
}

#[test]
fn test_list_prepend() {
    let values = List::Cons(String::from("second"), Box::new(List::Nil));
    let values = list_prepend(values, String::from("first"));
    assert_eq!(list_len(&values), 2);
    assert_eq!(list_front(&values).map(|s| s.as_str()), Some("first"));
}

fn list_uncons<T>(values: List<T>) -> Option<(T, List<T>)> {
    match values {
        List::Nil => None,
        List::Cons(head, next) => {
            Some((head, *next))
        },
    }
}

#[test]
fn test_list_uncons() {
    let values = List::Cons(String::from("first"), Box::new(List::Cons(
        String::from("second"), Box::new(List::Nil),
    )));
    let (head, tail) = list_uncons(values).expect("nonempty list");
    assert_eq!(head, "first");
    assert_eq!(list_front(&tail).map(|s| s.as_str()), Some("second"));
}
