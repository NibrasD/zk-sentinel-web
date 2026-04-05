use sentinel_core::{Result, SentinelError};

#[derive(Debug, Clone, PartialEq)]
pub enum Token {
    Pragma,
    Template,
    Component,
    Signal,
    Input,
    Output,
    Constraint, // ===
    AssignConstraint, // <==, ==>
    Assign, // <--
    Identifier(String),
    Number(String),
    Plus,
    Minus,
    Star,
    Slash,
    LBrace,
    RBrace,
    LParen,
    RParen,
    Semicolon,
    Eq,
    Dot,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Span {
    pub line_start: usize,
    pub col_start: usize,
    pub line_end: usize,
    pub col_end: usize,
}

pub struct Lexer<'a> {
    source: &'a str,
    position: usize,
    line: usize,
    col: usize,
}

impl<'a> Lexer<'a> {
    pub fn new(source: &'a str) -> Self {
        Self {
            source,
            position: 0,
            line: 1,
            col: 1,
        }
    }

    fn advance(&mut self) -> Option<char> {
        let c = self.source[self.position..].chars().next()?;
        self.position += c.len_utf8();
        if c == '\n' {
            self.line += 1;
            self.col = 1;
        } else {
            self.col += 1;
        }
        Some(c)
    }

    fn peek(&self) -> Option<char> {
        self.source[self.position..].chars().next()
    }

    fn peek_n(&self, n: usize) -> Option<char> {
        self.source[self.position..].chars().nth(n)
    }

    fn skip_whitespace_and_comments(&mut self) {
        while let Some(c) = self.peek() {
            if c.is_whitespace() {
                self.advance();
            } else if c == '/' && self.peek_n(1) == Some('/') {
                while let Some(c) = self.peek() {
                    if c == '\n' {
                        break;
                    }
                    self.advance();
                }
            } else {
                break;
            }
        }
    }

    pub fn tokenize(mut self) -> Result<Vec<(Token, Span)>> {
        let mut tokens = Vec::new();

        loop {
            self.skip_whitespace_and_comments();
            if self.position >= self.source.len() {
                break;
            }

            let start_line = self.line;
            let start_col = self.col;

            let c = self.peek().unwrap();
            let token = match c {
                '{' => { self.advance(); Token::LBrace }
                '}' => { self.advance(); Token::RBrace }
                '(' => { self.advance(); Token::LParen }
                ')' => { self.advance(); Token::RParen }
                ';' => { self.advance(); Token::Semicolon }
                '+' => { self.advance(); Token::Plus }
                '-' => { self.advance(); Token::Minus }
                '*' => { self.advance(); Token::Star }
                '/' => { self.advance(); Token::Slash }
                '.' => { self.advance(); Token::Dot }
                '=' => {
                    if self.peek_n(1) == Some('=') && self.peek_n(2) == Some('=') {
                        self.advance();
                        self.advance();
                        self.advance();
                        Token::Constraint
                    } else if self.peek_n(1) == Some('=') && self.peek_n(2) == Some('>') {
                        self.advance();
                        self.advance();
                        self.advance();
                        Token::AssignConstraint
                    } else {
                        self.advance();
                        Token::Eq
                    }
                }
                '<' => {
                    if self.peek_n(1) == Some('=') && self.peek_n(2) == Some('=') {
                        self.advance();
                        self.advance();
                        self.advance();
                        Token::AssignConstraint
                    } else if self.peek_n(1) == Some('-') && self.peek_n(2) == Some('-') {
                        self.advance();
                        self.advance();
                        self.advance();
                        Token::Assign
                    } else {
                        self.advance();
                        return Err(SentinelError::ParseError(format!("Unexpected character '<' at {}:{}", self.line, self.col)));
                    }
                }
                c if c.is_alphabetic() || c == '_' => {
                    let mut ident = String::new();
                    while let Some(c) = self.peek() {
                        if c.is_alphanumeric() || c == '_' {
                            ident.push(c);
                            self.advance();
                        } else {
                            break;
                        }
                    }
                    match ident.as_str() {
                        "pragma" => Token::Pragma,
                        "template" => Token::Template,
                        "component" => Token::Component,
                        "signal" => Token::Signal,
                        "input" => Token::Input,
                        "output" => Token::Output,
                        _ => Token::Identifier(ident),
                    }
                }
                c if c.is_digit(10) => {
                    let mut num = String::new();
                    while let Some(c) = self.peek() {
                        if c.is_digit(10) {
                            num.push(c);
                            self.advance();
                        } else {
                            break;
                        }
                    }
                    Token::Number(num)
                }
                _ => {
                    return Err(SentinelError::ParseError(format!("Unexpected character '{}' at {}:{}", c, self.line, self.col)));
                }
            };

            let span = Span {
                line_start: start_line,
                col_start: start_col,
                line_end: self.line,
                col_end: self.col,
            };
            tokens.push((token, span));
        }

        Ok(tokens)
    }
}

pub fn tokenize(source: &str) -> Result<Vec<(Token, Span)>> {
    Lexer::new(source).tokenize()
}
