// src/parser.rs
use chumsky::prelude::*;
use crate::ast::*;

// 创建解析器
pub fn parser<'a>() -> impl Parser<'a, &'a str, Program, extra::Err<Rich<'a, char>>> + Clone + 'a {
    let ident = text::ascii::ident().padded();

    let expr = recursive(move |expr| {
        let ident = text::ascii::ident().padded();
        let number = text::int(10)
            .then(just('.').then(text::digits(10)).or_not())
            .to_slice()
            .map(move |s: &str| s.parse::<f64>().expect("Invalid number"))
            .map(Expr::Number)
            .padded();

        let atom = number
            .or(ident.clone()
                .then(
                    expr.clone()
                        .separated_by(just(',').padded())
                        .collect::<Vec<_>>()
                        .delimited_by(just('(').padded(), just(')').padded()),
                )
                .map(move |(name, args): (&str, Vec<Expr>)| Expr::Call(name.to_string(), args)))
            .or(ident.clone().map(move |s: &str| Expr::Variable(s.to_string())))
            .or(expr.clone().delimited_by(just('(').padded(), just(')').padded()));

        let product = atom.clone().foldl(
            one_of("*/").padded().then(atom.clone()).repeated(),
            move |lhs, (op, rhs)| {
                let op = match op {
                    '*' => Op::Mul,
                    '/' => Op::Div,
                    _ => unreachable!(),
                };
                Expr::Binary(Box::new(lhs), op, Box::new(rhs))
            },
        );

        let sum = product.clone().foldl(
            one_of("+-").padded().then(product.clone()).repeated(),
            move |lhs, (op, rhs)| {
                let op = match op {
                    '+' => Op::Add,
                    '-' => Op::Sub,
                    _ => unreachable!(),
                };
                Expr::Binary(Box::new(lhs), op, Box::new(rhs))
            },
        );

        sum
    });

    let func = just("fn").padded()
        .ignore_then(ident.clone())
        .then(
            ident
                .separated_by(just(',').padded())
                .collect::<Vec<_>>()
                .delimited_by(just('(').padded(), just(')').padded()),
        )
        .then(expr.delimited_by(just('{').padded(), just('}').padded()))
        .map(move |((name, args), body): ((&str, Vec<&str>), Expr)| Function {
            name: name.to_string(),
            args: args.into_iter().map(move |s: &str| s.to_string()).collect(),
            body,
        });

    func.repeated().collect::<Vec<_>>().then_ignore(end())
}