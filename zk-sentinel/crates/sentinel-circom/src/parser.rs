use crate::ast::*;
use crate::lexer::{Token, Span};
use sentinel_core::{Result, SentinelError};

pub struct Parser {
    tokens: Vec<(Token, Span)>,
    position: usize,
}

impl Parser {
    pub fn new(tokens: Vec<(Token, Span)>) -> Self {
        Self { tokens, position: 0 }
    }

    fn peek(&self) -> Option<&(Token, Span)> {
        self.tokens.get(self.position)
    }

    fn advance(&mut self) -> Option<&(Token, Span)> {
        let token = self.tokens.get(self.position);
        self.position += 1;
        token
    }

    fn expect(&mut self, expected: Token) -> Result<Span> {
        match self.advance() {
            Some((token, span)) if *token == expected => Ok(span.clone()),
            Some((token, span)) => Err(SentinelError::ParseError(format!(
                "Expected {:?}, found {:?} at {}:{}",
                expected, token, span.line_start, span.col_start
            ))),
            None => Err(SentinelError::ParseError(format!("Expected {:?}, found EOF", expected))),
        }
    }

    fn expect_ident(&mut self) -> Result<(String, Span)> {
        match self.advance() {
            Some((Token::Identifier(name), span)) => Ok((name.clone(), span.clone())),
            Some((token, span)) => Err(SentinelError::ParseError(format!(
                "Expected identifier, found {:?} at {}:{}",
                token, span.line_start, span.col_start
            ))),
            None => Err(SentinelError::ParseError("Expected identifier, found EOF".to_string())),
        }
    }

    pub fn parse(&mut self) -> Result<CircomFile> {
        let mut templates = Vec::new();
        let mut main_component = None;

        while let Some((token, _)) = self.peek() {
            match token {
                Token::Pragma => {
                    self.advance();
                    self.expect_ident()?; // circom
                    self.advance(); // version number
                    while let Some((t, _)) = self.peek() {
                        if *t == Token::Semicolon {
                            break;
                        }
                        self.advance();
                    }
                    self.expect(Token::Semicolon)?;
                }
                Token::Template => {
                    templates.push(self.parse_template()?);
                }
                Token::Component => {
                    main_component = Some(self.parse_component()?);
                }
                _ => {
                    return Err(SentinelError::ParseError(format!("Unexpected token at top level: {:?}", token)));
                }
            }
        }

        Ok(CircomFile {
            templates,
            main_component,
        })
    }

    fn parse_template(&mut self) -> Result<TemplateDef> {
        let start_span = self.expect(Token::Template)?;
        let (name, _) = self.expect_ident()?;
        self.expect(Token::LParen)?;
        self.expect(Token::RParen)?;
        self.expect(Token::LBrace)?;

        let mut signals = Vec::new();
        let mut statements = Vec::new();

        while let Some((token, _)) = self.peek() {
            if *token == Token::RBrace {
                break;
            }
            if *token == Token::Signal {
                signals.push(self.parse_signal()?);
            } else {
                statements.push(self.parse_statement()?);
            }
        }

        let end_span = self.expect(Token::RBrace)?;

        Ok(TemplateDef {
            name,
            signals,
            statements,
            span: Span {
                line_start: start_span.line_start,
                col_start: start_span.col_start,
                line_end: end_span.line_end,
                col_end: end_span.col_end,
            },
        })
    }

    fn parse_signal(&mut self) -> Result<SignalDecl> {
        let start_span = self.expect(Token::Signal)?;
        let mut kind = SignalKind::Intermediate;
        
        if let Some((Token::Input, _)) = self.peek() {
            self.advance();
            kind = SignalKind::Input;
        } else if let Some((Token::Output, _)) = self.peek() {
            self.advance();
            kind = SignalKind::Output;
        }

        let (name, _) = self.expect_ident()?;
        let end_span = self.expect(Token::Semicolon)?;

        Ok(SignalDecl {
            name,
            kind,
            span: Span {
                line_start: start_span.line_start,
                col_start: start_span.col_start,
                line_end: end_span.line_end,
                col_end: end_span.col_end,
            },
        })
    }

    fn parse_statement(&mut self) -> Result<Statement> {
        let left = self.parse_expression()?;
        
        let (token, span) = self.advance().unwrap().clone();
        
        let stmt = match token {
            Token::Constraint => {
                let right = self.parse_expression()?;
                self.expect(Token::Semicolon)?;
                Statement::Constraint(ConstraintStmt { left, right, span })
            }
            Token::AssignConstraint => {
                let right = self.parse_expression()?;
                self.expect(Token::Semicolon)?;
                Statement::AssignConstraint(AssignConstraintStmt { left, right, span })
            }
            Token::Assign | Token::Eq => {
                let right = self.parse_expression()?;
                self.expect(Token::Semicolon)?;
                Statement::Assign(AssignStmt { left, right, span })
            }
            _ => {
                return Err(SentinelError::ParseError(format!("Unexpected token in statement: {:?}", token)));
            }
        };

        Ok(stmt)
    }

    fn parse_expression(&mut self) -> Result<Expression> {
        self.parse_term()
    }

    fn parse_term(&mut self) -> Result<Expression> {
        let mut expr = self.parse_factor()?;

        while let Some((token, span)) = self.peek() {
            let op = match token {
                Token::Plus => BinOp::Add,
                Token::Minus => BinOp::Sub,
                _ => break,
            };
            let span = span.clone();
            self.advance();
            let right = self.parse_factor()?;
            expr = Expression::BinOp(Box::new(expr), op, Box::new(right), span);
        }

        Ok(expr)
    }

    fn parse_factor(&mut self) -> Result<Expression> {
        let mut expr = self.parse_primary()?;

        while let Some((token, span)) = self.peek() {
            let op = match token {
                Token::Star => BinOp::Mul,
                Token::Slash => BinOp::Div,
                _ => break,
            };
            let span = span.clone();
            self.advance();
            let right = self.parse_primary()?;
            expr = Expression::BinOp(Box::new(expr), op, Box::new(right), span);
        }

        Ok(expr)
    }

    fn parse_primary(&mut self) -> Result<Expression> {
        let (token, span) = self.advance().unwrap().clone();
        match token {
            Token::Identifier(name) => Ok(Expression::Identifier(name, span)),
            Token::Number(val) => Ok(Expression::Literal(val, span)),
            Token::LParen => {
                let expr = self.parse_expression()?;
                self.expect(Token::RParen)?;
                Ok(expr)
            }
            _ => Err(SentinelError::ParseError(format!("Unexpected token in expression: {:?}", token))),
        }
    }

    fn parse_component(&mut self) -> Result<ComponentDef> {
        let start_span = self.expect(Token::Component)?;
        let (name, _) = self.expect_ident()?;
        self.expect(Token::Eq)?;
        let (template_name, _) = self.expect_ident()?;
        self.expect(Token::LParen)?;
        self.expect(Token::RParen)?;
        let end_span = self.expect(Token::Semicolon)?;

        Ok(ComponentDef {
            name,
            template_name,
            span: Span {
                line_start: start_span.line_start,
                col_start: start_span.col_start,
                line_end: end_span.line_end,
                col_end: end_span.col_end,
            },
        })
    }
}

pub fn parse(tokens: Vec<(Token, Span)>) -> Result<CircomFile> {
    Parser::new(tokens).parse()
}
