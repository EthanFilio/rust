enum Expr {
    Number(i64),
    Add(Box<Expr>, Box<Expr>),
    Multiply(Box<Expr>, Box<Expr>),
    Subtract(Box<Expr>, Box<Expr>),
}

fn eval_tagged(expression: &Expr) -> i64 {
    match expression {
        Expr::Number(n) => *n,
        Expr::Add(expr1, expr2) => {
            let addend1 = eval_tagged(expr1);
            let addend2 = eval_tagged(&expr2);
            addend1 + addend2
        },
        Expr::Multiply(expr1, expr2) => {
            let factor1 = eval_tagged(expr1);
            let factor2 = eval_tagged(expr2);
            factor1 * factor2
        },
        Expr::Subtract(expr1, expr2) => {
            let minuend = eval_tagged(expr1);
            let subtrahend = eval_tagged(expr2);
            minuend - subtrahend
        },
    }
}

#[test]
fn test_eval_tagged() {
    let mut expression = Expr::Add(
        Box::new(Expr::Number(3)),
        Box::new(Expr::Multiply(
            Box::new(Expr::Number(4)), Box::new(Expr::Number(2)),
        )),
    );
    assert_eq!(eval_tagged(&expression), 11);

    expression = Expr::Number(69);
    assert_eq!(eval_tagged(&expression), 69);
}

#[test]
fn test_tagged_subtraction() {
    let expression = Expr::Add(
        Box::new(Expr::Subtract(
            Box::new(Expr::Number(10)), Box::new(Expr::Number(4)),
        )),
        Box::new(Expr::Number(3)),
    );
    assert_eq!(eval_tagged(&expression), 9);
}

trait Evaluate {
    fn eval(&self) -> i64;
}

struct Number {
    value: i64,
}

struct Sum {
    left: Box<dyn Evaluate>,
    right: Box<dyn Evaluate>,
}

struct Product {
    left: Box<dyn Evaluate>,
    right: Box<dyn Evaluate>,
}

impl Evaluate for Number {
    fn eval(&self) -> i64 {
        self.value
    }
}

impl Evaluate for Sum {
    fn eval(&self) -> i64 {
        self.left.eval() + self.right.eval()
    }
}

impl Evaluate for Product {
    fn eval(&self) -> i64 {
        self.left.eval() * self.right.eval()
    }
}

#[test]
fn test_trait_evaluation() {
    let expression = Sum {
        left: Box::new(Number { value: 3 }),
        right: Box::new(Product {
            left: Box::new(Number { value: 4 }),
            right: Box::new(Number { value: 2 }),
        }),
    };
    assert_eq!(expression.eval(), 11);
}

fn eval_one<T: Evaluate>(expression: &T) -> i64 {
    expression.eval()
}

#[test]
fn test_eval_one() {
    let expression = Number { value: 12 };
    assert_eq!(eval_one(&expression), 12);

    let expression = Sum {
        left: Box::new(Number { value: 6 }),
        right: Box::new(Number { value: 7 }),
    };
    assert_eq!(eval_one(&expression), 13);

    let expression = Sum {
        left: Box::new(Number { value: 6 }),
        right: Box::new(Product {
            left: Box::new(Number { value: 3 }),
            right: Box::new(Number { value: 4 }),
        }),
    };
    assert_eq!(eval_one(&expression), 18);

}

fn eval_all(expressions: &[Box<dyn Evaluate>]) -> Vec<i64> {
    expressions.iter()
        .map(|expr| expr.eval())
        .collect()
}

#[test]
fn test_eval_all() {
    let expressions: Vec<Box<dyn Evaluate>> = vec![
        Box::new(Number { value: 7 }),
        Box::new(Product {
            left: Box::new(Number { value: 3 }),
            right: Box::new(Number { value: 4 }),
        }),
    ];
    assert_eq!(eval_all(&expressions), vec![7, 12]);
}

struct Difference {
    left: Box<dyn Evaluate>,
    right: Box<dyn Evaluate>,
}

impl Evaluate for Difference {
    fn eval(&self) -> i64 {
        self.left.eval() - self.right.eval()
    }
}

#[test]
fn test_trait_extension() {
    let difference = Difference {
        left: Box::new(Number { value: 10 }),
        right: Box::new(Number { value: 4 }),
    };
    assert_eq!(eval_one(&difference), 6);
    let expressions: Vec<Box<dyn Evaluate>> = vec![
        Box::new(difference),
        Box::new(Sum {
            left: Box::new(Difference {
                left: Box::new(Number { value: 8 }),
                right: Box::new(Number { value: 3 }),
            }),
            right: Box::new(Number { value: 2 }),
        }),
    ];
    assert_eq!(eval_all(&expressions), vec![6, 7]);
}