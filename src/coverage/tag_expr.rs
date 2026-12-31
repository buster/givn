//! Boolean tag expressions for scenario selection (`--tags`).
//!
//! Grammar (lowercase keywords, `@tag` tokens, parentheses):
//! `or` binds loosest, then `and`, then `not`. Tags are stored without the
//! leading `@`, matching the `gherkin` crate's tag representation.

use anyhow::{Result, bail};

#[derive(Debug, Clone, PartialEq, Eq)]
enum Token {
    Tag(String),
    And,
    Or,
    Not,
    LeftParen,
    RightParen,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Expr {
    Tag(String),
    Not(Box<Expr>),
    And(Box<Expr>, Box<Expr>),
    Or(Box<Expr>, Box<Expr>),
}

/// A parsed tag expression that can be evaluated against inherited tags.
#[derive(Debug, Clone)]
pub struct TagExpression {
    expr: Expr,
}

impl TagExpression {
    /// Parse an expression, reporting failures as `invalid tag expression "<expr>": <reason>`.
    pub fn parse(source: &str) -> Result<Self> {
        let invalid =
            |reason: &str| anyhow::anyhow!("invalid tag expression \"{source}\": {reason}");
        let tokens = tokenize(source).map_err(|reason| invalid(&reason))?;
        if tokens.is_empty() {
            bail!("invalid tag expression \"{source}\": empty expression");
        }
        let mut parser = Parser {
            tokens: &tokens,
            position: 0,
        };
        let expr = parser.parse_or().map_err(|reason| invalid(&reason))?;
        if parser.peek().is_some() {
            let reason = match parser.peek() {
                Some(Token::RightParen) => "unmatched ')'",
                _ => "unexpected token after expression",
            };
            bail!("invalid tag expression \"{source}\": {reason}");
        }
        Ok(Self { expr })
    }

    /// Evaluate the expression against the inherited tags of a scenario.
    pub fn eval(&self, tags: &[String]) -> bool {
        eval_expr(&self.expr, tags)
    }
}

fn tokenize(source: &str) -> std::result::Result<Vec<Token>, String> {
    let mut tokens = Vec::new();
    let mut chars = source.chars().peekable();
    while let Some(&ch) = chars.peek() {
        if ch.is_whitespace() {
            chars.next();
            continue;
        }
        match ch {
            '(' => {
                chars.next();
                tokens.push(Token::LeftParen);
            }
            ')' => {
                chars.next();
                tokens.push(Token::RightParen);
            }
            '@' => {
                chars.next();
                let mut tag = String::new();
                while let Some(&next) = chars.peek() {
                    if next.is_whitespace() || next == '(' || next == ')' {
                        break;
                    }
                    tag.push(next);
                    chars.next();
                }
                if tag.is_empty() {
                    return Err("empty tag after '@'".to_string());
                }
                tokens.push(Token::Tag(tag));
            }
            _ => {
                let mut word = String::new();
                while let Some(&next) = chars.peek() {
                    if next.is_whitespace() || next == '(' || next == ')' {
                        break;
                    }
                    word.push(next);
                    chars.next();
                }
                match word.as_str() {
                    "and" => tokens.push(Token::And),
                    "or" => tokens.push(Token::Or),
                    "not" => tokens.push(Token::Not),
                    other => return Err(format!("unknown token '{other}'")),
                }
            }
        }
    }
    Ok(tokens)
}

struct Parser<'a> {
    tokens: &'a [Token],
    position: usize,
}

impl Parser<'_> {
    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.position)
    }

    fn parse_or(&mut self) -> std::result::Result<Expr, String> {
        let mut left = self.parse_and()?;
        while matches!(self.peek(), Some(Token::Or)) {
            self.position += 1;
            let right = self.parse_and()?;
            left = Expr::Or(Box::new(left), Box::new(right));
        }
        Ok(left)
    }

    fn parse_and(&mut self) -> std::result::Result<Expr, String> {
        let mut left = self.parse_not()?;
        while matches!(self.peek(), Some(Token::And)) {
            self.position += 1;
            let right = self.parse_not()?;
            left = Expr::And(Box::new(left), Box::new(right));
        }
        Ok(left)
    }

    fn parse_not(&mut self) -> std::result::Result<Expr, String> {
        if matches!(self.peek(), Some(Token::Not)) {
            self.position += 1;
            let inner = self.parse_not()?;
            return Ok(Expr::Not(Box::new(inner)));
        }
        self.parse_primary()
    }

    fn parse_primary(&mut self) -> std::result::Result<Expr, String> {
        match self.peek() {
            Some(Token::Tag(tag)) => {
                let tag = tag.clone();
                self.position += 1;
                Ok(Expr::Tag(tag))
            }
            Some(Token::LeftParen) => {
                self.position += 1;
                let expr = self.parse_or()?;
                match self.peek() {
                    Some(Token::RightParen) => {
                        self.position += 1;
                        Ok(expr)
                    }
                    _ => Err("unmatched '('".to_string()),
                }
            }
            Some(Token::RightParen) => Err("unexpected ')'".to_string()),
            Some(Token::And) | Some(Token::Or) | Some(Token::Not) => {
                Err("expected a tag or '('".to_string())
            }
            None => Err("unexpected end of expression".to_string()),
        }
    }
}

fn eval_expr(expr: &Expr, tags: &[String]) -> bool {
    match expr {
        Expr::Tag(tag) => tags.iter().any(|candidate| candidate == tag),
        Expr::Not(inner) => !eval_expr(inner, tags),
        Expr::And(left, right) => eval_expr(left, tags) && eval_expr(right, tags),
        Expr::Or(left, right) => eval_expr(left, tags) || eval_expr(right, tags),
    }
}
