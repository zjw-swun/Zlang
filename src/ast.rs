// src/ast.rs

#[derive(Debug, Clone)]
pub enum Expr {
    Number(f64),
    Variable(String),
    Binary(Box<Expr>, Op, Box<Expr>),
    Call(String, Vec<Expr>),
}

#[derive(Debug, Clone, Copy)]
pub enum Op { Add, Sub, Mul, Div }

#[derive(Debug, Clone)]
pub struct Function {
    pub name: String,
    pub args: Vec<String>,
    pub body: Expr,
}

// 一个完整的文件就是一个程序
pub type Program = Vec<Function>;