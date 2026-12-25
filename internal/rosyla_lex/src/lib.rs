use logos::{Logos, SpannedIter};

#[derive(Clone, Copy, Debug, Logos, PartialEq)]
#[logos(skip(r"[ \t\r\n\f]+"))]
#[logos(skip(r"//[^\r\n]*", allow_greedy = true))]
#[logos(skip(r"/\*[^*]*\*+(?:[^/*][^*]*\*+)*/"))]
pub enum Token {
    #[token("let")]
    Let,
    #[token("mut")]
    Mut,
    #[token("fun")]
    Fun,
    #[token("if")]
    If,
    #[token("else")]
    Else,
    #[token("public")]
    Public,
    #[token("struct")]
    Struct,
    #[token("enum")]
    Enum,
    #[token("trait")]
    Trait,
    #[token("impl")]
    Impl,
    #[token("where")]
    Where,
    #[token("unsafe")]
    Unsafe,
    #[token("extern")]
    Extern,
    #[token("ptr")]
    Ptr,
    #[token("return")]
    Return,
    #[token("true")]
    True,
    #[token("false")]
    False,
    #[token("null")]
    Null,
    #[regex(r"[0-9]+")]
    Integer,
    #[regex(r"[A-Za-z_][A-Za-z0-9_]*(::[A-Za-z_][A-Za-z0-9_]*)*")]
    Identifier,
    #[regex(r#""([^"\\]|\\.)*""#)]
    StringLiteral,
    #[token("+")]
    Plus,
    #[token("-")]
    Minus,
    #[token("*")]
    Star,
    #[token("/")]
    Slash,
    #[token("!")]
    Bang,
    #[token("==")]
    EqEq,
    #[token("!=")]
    NotEq,
    #[token("<")]
    Less,
    #[token("<=")]
    LessEq,
    #[token(">")]
    Greater,
    #[token(">=")]
    GreaterEq,
    #[token("&&")]
    AndAnd,
    #[token("||")]
    OrOr,
    #[token("=")]
    Equal,
    #[token(";")]
    Semicolon,
    #[token("(")]
    LParen,
    #[token(")")]
    RParen,
    #[token("{")]
    LBrace,
    #[token("}")]
    RBrace,
    #[token("[")]
    LBracket,
    #[token("]")]
    RBracket,
    #[token(":")]
    Colon,
    #[token(",")]
    Comma,
    #[token(".")]
    Dot,
}

pub fn lex(source: &str) -> SpannedIter<'_, Token> {
    Token::lexer(source).spanned()
}

#[cfg(test)]
mod tests {
    use super::{Token, lex};

    #[test]
    fn lexes_keywords_identifiers_and_symbols() {
        let tokens: Vec<_> = lex("let mut count = 1;")
            .map(|(token, span)| (token.unwrap(), span))
            .collect();

        assert_eq!(
            tokens,
            vec![
                (Token::Let, 0..3),
                (Token::Mut, 4..7),
                (Token::Identifier, 8..13),
                (Token::Equal, 14..15),
                (Token::Integer, 16..17),
                (Token::Semicolon, 17..18),
            ]
        );
    }

    #[test]
    fn skips_line_and_block_comments() {
        let tokens: Vec<_> = lex("let /* comment */ x = 1; // tail")
            .map(|(token, _)| token.unwrap())
            .collect();
        assert_eq!(tokens, vec![Token::Let, Token::Identifier, Token::Equal, Token::Integer, Token::Semicolon]);
    }
}
