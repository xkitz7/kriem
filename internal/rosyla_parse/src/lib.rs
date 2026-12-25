use lalrpop_util::lalrpop_mod;
use rosyla_lex::lex;
use std::ops::Range;

lalrpop_mod!(parser);

#[derive(Clone, Debug, PartialEq)]
pub enum Expr {
    Integer(String),
    Identifier(String),
    String(String),
    Unary { op: UnaryOp, expr: Box<Expr> },
    Binary { op: BinaryOp, lhs: Box<Expr>, rhs: Box<Expr> },
    Call { callee: Box<Expr>, args: Vec<Expr> },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum UnaryOp { Negate, Not }

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum BinaryOp {
    Add, Sub, Mul, Div, Eq, NotEq, Less, LessEq, Greater, GreaterEq, And, Or,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Stmt {
    Let { mutable: bool, name: String, value: Expr },
    Expr(Expr),
    Return(Option<Expr>),
    Block(Vec<Stmt>),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Function { pub name: String, pub params: Vec<String>, pub body: Vec<Stmt> }

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Ast { pub statements: Vec<Stmt>, pub functions: Vec<Function> }

#[derive(Clone, Debug, PartialEq)]
pub enum AstItem { Statement(Stmt), Function(Function) }

#[derive(Clone, Debug, PartialEq)]
pub struct ParseDiagnostic {
    pub message: String,
    pub span: Range<usize>,
    pub kind: DiagnosticKind,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum DiagnosticKind { Error, Warning }

pub fn render_diagnostic(path: &str, source: &str, diagnostic: &ParseDiagnostic) -> String {
    let offset = diagnostic.span.start.min(source.len());
    let prefix = &source[..offset];
    let line = prefix.bytes().filter(|&byte| byte == b'\n').count() + 1;
    let column = prefix.rsplit('\n').next().map_or(0, str::len) + 1;
    let source_line = source.split('\n').nth(line - 1).unwrap_or_default();
    let width = diagnostic.span.end.saturating_sub(diagnostic.span.start).max(1);
    let caret = " ".repeat(column.saturating_sub(1)) + &"^".repeat(width);
    let (severity, label) = match diagnostic.kind {
        DiagnosticKind::Error => ("x", "Error!"),
        DiagnosticKind::Warning => ("w", "Warning!"),
    };
    format!(
        "{severity} {label}: {}\n\n  ==> {path}:{line}:{column}\n\n   |\n{line}  | {source_line}\n   | {caret}\n   => note: parser diagnostic\n   => help: review the indicated source\n   => fix: correct the source near the caret\n",
        diagnostic.message
    )
}

fn edit_distance(a: &str, b: &str) -> usize {
    let mut previous: Vec<usize> = (0..=b.chars().count()).collect();
    for (i, a_char) in a.chars().enumerate() {
        let mut current = vec![i + 1];
        for (j, b_char) in b.chars().enumerate() {
            let substitution = previous[j] + usize::from(a_char != b_char);
            let insertion = current[j] + 1;
            let deletion = previous[j + 1] + 1;
            current.push(substitution.min(insertion).min(deletion));
        }
        previous = current;
    }
    previous[b.chars().count()]
}

pub fn parse(source: &str) -> (Ast, Vec<ParseDiagnostic>) {
    let mut diagnostics = Vec::new();
    for (token, span) in lex(source).filter_map(|(token, span)| token.ok().map(|token| (token, span))) {
        if token == rosyla_lex::Token::Identifier {
            let word = &source[span.clone()];
            if ["let", "mut", "fun", "if", "else", "return"].iter()
                .any(|candidate| edit_distance(word, candidate) == 1 && *candidate != word)
            {
                diagnostics.push(ParseDiagnostic {
                    message: format!("unknown identifier `{word}`; did you mean a keyword?"),
                    span,
                    kind: DiagnosticKind::Warning,
                });
            }
        }
    }

    match parser::AstParser::new().parse(source) {
        Ok(ast) => (ast, diagnostics),
        Err(error) => {
            let (start, end) = match &error {
                lalrpop_util::ParseError::InvalidToken { location } => (*location, *location + 1),
                lalrpop_util::ParseError::UnrecognizedEof { location, .. } => (*location, *location),
                lalrpop_util::ParseError::UnrecognizedToken { token: (start, _, end), .. } => (*start, *end),
                lalrpop_util::ParseError::ExtraToken { token: (start, _, end) } => (*start, *end),
                lalrpop_util::ParseError::User { .. } => (0, 0),
            };
            diagnostics.push(ParseDiagnostic {
                message: error.to_string(),
                span: start..end.max(start),
                kind: DiagnosticKind::Error,
            });
            (Ast::default(), diagnostics)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_lalrpop_precedence() {
        let (ast, diagnostics) = parse("let x = 1 + 2 * 3;");
        assert!(diagnostics.is_empty());
        assert_eq!(ast.statements[0], Stmt::Let {
            mutable: false,
            name: "x".to_owned(),
            value: Expr::Binary {
                op: BinaryOp::Add,
                lhs: Box::new(Expr::Integer("1".to_owned())),
                rhs: Box::new(Expr::Binary {
                    op: BinaryOp::Mul,
                    lhs: Box::new(Expr::Integer("2".to_owned())),
                    rhs: Box::new(Expr::Integer("3".to_owned())),
                }),
            },
        });
    }

    #[test]
    fn parses_function_block_call_and_return() {
        let (ast, diagnostics) = parse("fun main(x) { let y = foo(x, 2); return y + 1; }");
        assert!(diagnostics.is_empty());
        assert_eq!(ast.functions.len(), 1);
        assert_eq!(ast.functions[0].name, "main");
        assert_eq!(ast.functions[0].body.len(), 2);
    }

    #[test]
    fn reports_missing_semicolon() {
        let (_, diagnostics) = parse("let x = 1");
        assert!(!diagnostics.is_empty());
    }

    #[test]
    fn diagnostic_has_plain_sections() {
        let diagnostic = ParseDiagnostic {
            message: "bad".to_owned(), span: 4..5, kind: DiagnosticKind::Error,
        };
        let rendered = render_diagnostic("main.km", "let x", &diagnostic);
        assert!(rendered.starts_with("x Error!: bad"));
        assert!(rendered.contains("=> note:"));
        assert!(rendered.contains("=> help:"));
        assert!(rendered.contains("=> fix:"));
        assert!(!rendered.contains("\x1b"));
    }
}
