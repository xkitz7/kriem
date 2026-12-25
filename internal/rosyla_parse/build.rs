use std::fs;
use std::path::Path;

const GRAMMAR: &str = r##"
use crate::{Ast, AstItem, BinaryOp, Expr, Function, Stmt, UnaryOp};

grammar;

match {
    r"\s+" => {},
    r"//[^\r\n]*" => {},
    r"/\*([^*]|\*[^*/])*\*/" => {},
    r"[0-9]+" => Integer,
    r"[A-Za-z_][A-Za-z0-9_]*(::[A-Za-z_][A-Za-z0-9_]*)*" => Identifier,
    r#""([^"\\]|\\.)*""# => StringLiteral,
    "let" => "let",
    "mut" => "mut",
    "fun" => "fun",
    "return" => "return",
    "==" => "==",
    "!=" => "!=",
    "<=" => "<=",
    ">=" => ">=",
    "||" => "||",
    "&&" => "&&",
    "+" => "+",
    "-" => "-",
    "*" => "*",
    "/" => "/",
    "<" => "<",
    ">" => ">",
    "!" => "!",
    "=" => "=",
    ";" => ";",
    "(" => "(",
    ")" => ")",
    "{" => "{",
    "}" => "}",
    "," => ",",
}

pub Ast: Ast = <items:(Top)*> => {
    let mut ast = Ast::default();
    for item in items {
        match item {
            AstItem::Statement(statement) => ast.statements.push(statement),
            AstItem::Function(function) => ast.functions.push(function),
        }
    }
    ast
};

Top: AstItem = {
    <f:Function> => AstItem::Function(f),
    <s:Statement> => AstItem::Statement(s),
};

Function: Function =
    "fun" <name:Identifier> "(" <params:Params> ")" <body:Block> =>
    Function { name: name.to_owned(), params: params.into_iter().map(str::to_owned).collect(), body };

Params: Vec<&'input str> = {
    <head:Identifier> <tail:("," <Identifier>)*> => {
        let mut params = vec![head];
        params.extend(tail);
        params
    },
    => Vec::new(),
};

Block: Vec<Stmt> = "{" <s:(Statement)*> "}" => s;

Statement: Stmt = {
    "let" <mutable:"mut"?> <name:Identifier> "=" <value:Expr> ";" =>
        Stmt::Let { mutable: mutable.is_some(), name: name.to_owned(), value },
    "return" <value:(Expr)?> ";" => Stmt::Return(value),
    "{" <s:(Statement)*> "}" => Stmt::Block(s),
    <e:Expr> ";" => Stmt::Expr(e),
};

Expr: Expr = Or;

Or: Expr = {
    <l:Or> "||" <r:And> => Expr::Binary { op: BinaryOp::Or, lhs: Box::new(l), rhs: Box::new(r) },
    And,
};

And: Expr = {
    <l:And> "&&" <r:Equality> => Expr::Binary { op: BinaryOp::And, lhs: Box::new(l), rhs: Box::new(r) },
    Equality,
};

Equality: Expr = {
    <l:Equality> "==" <r:Comparison> => Expr::Binary { op: BinaryOp::Eq, lhs: Box::new(l), rhs: Box::new(r) },
    <l:Equality> "!=" <r:Comparison> => Expr::Binary { op: BinaryOp::NotEq, lhs: Box::new(l), rhs: Box::new(r) },
    Comparison,
};

Comparison: Expr = {
    <l:Comparison> "<" <r:Additive> => Expr::Binary { op: BinaryOp::Less, lhs: Box::new(l), rhs: Box::new(r) },
    <l:Comparison> "<=" <r:Additive> => Expr::Binary { op: BinaryOp::LessEq, lhs: Box::new(l), rhs: Box::new(r) },
    <l:Comparison> ">" <r:Additive> => Expr::Binary { op: BinaryOp::Greater, lhs: Box::new(l), rhs: Box::new(r) },
    <l:Comparison> ">=" <r:Additive> => Expr::Binary { op: BinaryOp::GreaterEq, lhs: Box::new(l), rhs: Box::new(r) },
    Additive,
};

Additive: Expr = {
    <l:Additive> "+" <r:Multiplicative> => Expr::Binary { op: BinaryOp::Add, lhs: Box::new(l), rhs: Box::new(r) },
    <l:Additive> "-" <r:Multiplicative> => Expr::Binary { op: BinaryOp::Sub, lhs: Box::new(l), rhs: Box::new(r) },
    Multiplicative,
};

Multiplicative: Expr = {
    <l:Multiplicative> "*" <r:Unary> => Expr::Binary { op: BinaryOp::Mul, lhs: Box::new(l), rhs: Box::new(r) },
    <l:Multiplicative> "/" <r:Unary> => Expr::Binary { op: BinaryOp::Div, lhs: Box::new(l), rhs: Box::new(r) },
    Unary,
};

Unary: Expr = {
    "-" <e:Unary> => Expr::Unary { op: UnaryOp::Negate, expr: Box::new(e) },
    "!" <e:Unary> => Expr::Unary { op: UnaryOp::Not, expr: Box::new(e) },
    Postfix,
};

Postfix: Expr = {
    <callee:Postfix> "(" <args:Arguments> ")" => Expr::Call { callee: Box::new(callee), args },
    Atom,
};

Arguments: Vec<Expr> = {
    <head:Expr> <tail:("," <Expr>)*> => { let mut args = vec![head]; args.extend(tail); args },
    => Vec::new(),
};

Atom: Expr = {
    <n:Integer> => Expr::Integer(n.to_owned()),
    <i:Identifier> => Expr::Identifier(i.to_owned()),
    <s:StringLiteral> => Expr::String(s[1..s.len()-1].replace("\\n", "\n").replace("\\\"", "\"")),
    "(" <e:Expr> ")" => e,
};
"##;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    let src = Path::new("src");
    fs::create_dir_all(src).expect("create parser source directory");
    fs::write(src.join("parser.lalrpop"), GRAMMAR).expect("generate parser grammar");
    lalrpop::process_root().expect("generate lalrpop parser");
}
