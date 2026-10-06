#![allow(missing_docs)]

mod error;
mod statement;
mod ty;

use std::{fmt, mem};

use mollie_lexer::{Lexer, Token};
use mollie_shared::Positioned;

pub use self::{
    error::{ParseError, ParseResult},
    statement::*,
    ty::*,
};

#[derive(Debug)]
pub struct Parser<'t> {
    tokens: &'t mut [Positioned<Token>],
    end: Positioned<Token>,
}

const fn placeholder() -> Positioned<Token> {
    Positioned {
        value: Token::EOF,
        span: mollie_shared::Span::new(0, 0, mollie_shared::SpanRange::new(0, 0, 0, 0)),
    }
}

impl<'t> Parser<'t> {
    #[must_use]
    pub fn new(tokens: &'t mut [Positioned<Token>]) -> Self {
        // Lexed tokens end with `EOF`; only an empty source has none, and its
        // errors are at its start.
        let end = tokens.last().cloned().unwrap_or_else(placeholder);

        Self { tokens, end }
    }

    #[must_use]
    pub fn sub<'s>(&self, tokens: &'s mut [Positioned<Token>]) -> Parser<'s> {
        let end = tokens.last().cloned().unwrap_or_else(|| self.end.clone());

        Parser { tokens, end }
    }

    #[must_use]
    pub fn current(&self) -> &Positioned<Token> {
        self.peek().unwrap_or(&self.end)
    }

    pub fn split(&mut self, start: &Token, end: &Token) -> ParseResult<([Positioned<Token>; 2], Self)> {
        let start_position = self.consume(start)?;
        let mut skip = 0usize;
        let mut end_index = None;

        for (index, token) in self.tokens.iter().enumerate() {
            if &token.value == start {
                skip += 1;
            } else if &token.value == end {
                if skip == 0 {
                    end_index = Some(index);

                    break;
                }

                skip -= 1;
            }
        }

        let Some(end_index) = end_index else {
            return Err(ParseError::expected_token(end, self.tokens.last().unwrap_or(&self.end)));
        };

        let (inside, rest) = mem::take(&mut self.tokens).split_at_mut(end_index);
        let Some((end_position, rest)) = rest.split_first_mut() else {
            unreachable!("the end token was found");
        };

        self.tokens = rest;

        let end_position = mem::replace(end_position, placeholder());

        Ok(([start_position, end_position.clone()], Parser {
            tokens: inside,
            end: end_position,
        }))
    }

    pub fn try_consume(&mut self, value: &Token) -> bool {
        self.next_if(|token| token == value).is_some()
    }

    pub fn try_consume_then<T, F: FnOnce(&mut Self) -> ParseResult<T>>(&mut self, value: &Token, func: F) -> ParseResult<Option<T>> {
        if self.try_consume(value) { func(self).map(Some) } else { Ok(None) }
    }

    fn verify_nth(&self, index: usize, token: &Token) -> ParseResult<()> {
        if self.peek_nth(index).is_some_and(|value| &value.value == token) {
            Ok(())
        } else {
            Err(ParseError::expected_token(token, self.peek_nth(index).unwrap_or(&self.end)))
        }
    }

    fn verify_nth_if<F: Fn(&Token) -> bool>(&self, index: usize, func: F) -> ParseResult<()> {
        if self.peek_nth(index).is_some_and(|value| func(&value.value)) {
            Ok(())
        } else {
            Err(ParseError::unexpected_token(self.peek_nth(index).unwrap_or(&self.end)))
        }
    }

    pub const fn len(&self) -> usize {
        self.tokens.len()
    }

    pub const fn is_empty(&self) -> bool {
        self.tokens.is_empty()
    }

    pub fn verify(&mut self, token: &Token) -> ParseResult<()> {
        self.verify_nth(0, token)
    }

    pub fn verify2(&mut self, token: &Token) -> ParseResult<()> {
        self.verify_nth(1, token)
    }

    pub fn verify3(&mut self, token: &Token) -> ParseResult<()> {
        self.verify_nth(2, token)
    }

    pub fn verify_if<F: Fn(&Token) -> bool>(&mut self, func: F) -> ParseResult<()> {
        self.verify_nth_if(0, func)
    }

    pub fn verify2_if<F: Fn(&Token) -> bool>(&mut self, func: F) -> ParseResult<()> {
        self.verify_nth_if(1, func)
    }

    pub fn verify3_if<F: Fn(&Token) -> bool>(&mut self, func: F) -> ParseResult<()> {
        self.verify_nth_if(2, func)
    }

    pub fn check_one_of(&mut self, values: &[Token]) -> bool {
        self.check_if(|v| values.contains(v))
    }

    pub fn check2_one_of(&mut self, values: &[Token]) -> bool {
        self.check2_if(|v| values.contains(v))
    }

    pub fn check3_one_of(&mut self, values: &[Token]) -> bool {
        self.check3_if(|v| values.contains(v))
    }

    pub fn check(&mut self, value: &Token) -> bool {
        self.check_if(|v| v == value)
    }

    pub fn check2(&mut self, value: &Token) -> bool {
        self.check2_if(|v| v == value)
    }

    pub fn check3(&mut self, value: &Token) -> bool {
        self.check3_if(|v| v == value)
    }

    pub fn check_if<F: Fn(&Token) -> bool>(&mut self, func: F) -> bool {
        self.peek_nth(0).is_some_and(|value| func(&value.value))
    }

    pub fn check2_if<F: Fn(&Token) -> bool>(&mut self, func: F) -> bool {
        self.peek_nth(1).is_some_and(|value| func(&value.value))
    }

    pub fn check3_if<F: Fn(&Token) -> bool>(&mut self, func: F) -> bool {
        self.peek_nth(2).is_some_and(|value| func(&value.value))
    }

    pub fn consume_separated<T: Parse>(&mut self, separator: &Token) -> ParseResult<Vec<Positioned<T>>> {
        let mut values = vec![T::parse(self)?];

        while self.try_consume(separator) {
            values.push(T::parse(self)?);
        }

        Ok(values)
    }

    pub fn consume_separated_until<T: Parse>(&mut self, separator: &Token, until: &Token) -> ParseResult<Vec<Positioned<T>>> {
        let mut values = vec![T::parse(self)?];

        while !self.check(until) {
            self.consume(separator)?;

            values.push(T::parse(self)?);
        }

        Ok(values)
    }

    pub fn consume_separated_in<T: Parse>(&mut self, separator: &Token, from: &Token, to: &Token) -> ParseResult<Positioned<Vec<Positioned<T>>>> {
        let from = self.consume(from)?;

        let mut values = vec![];

        while !self.check(to) {
            if !values.is_empty() {
                self.consume(separator)?;
            }

            if self.check(to) {
                break;
            }

            values.push(T::parse(self)?);
        }

        let to = self.consume(to)?;

        Ok(from.between(&to).wrap(values))
    }

    pub fn consume_in<T: Parse>(&mut self, from: &Token, to: &Token) -> ParseResult<Positioned<Vec<Positioned<T>>>> {
        let from = self.consume(from)?;

        let mut values = Vec::new();

        while !self.check(to) {
            values.push(T::parse(self)?);
        }

        let to = self.consume(to)?;

        Ok(from.between(&to).wrap(values))
    }

    pub fn consume_until<T: Parse>(&mut self, value: &Token) -> ParseResult<Vec<Positioned<T>>> {
        let mut values = Vec::new();

        while !self.check(value) {
            values.push(T::parse(self)?);
        }

        self.consume(value)?;

        Ok(values)
    }

    pub fn consume_while<T: Parse, F: Fn(&mut Self) -> bool>(&mut self, func: F) -> ParseResult<Vec<Positioned<T>>> {
        let mut values = Vec::new();

        while func(self) {
            values.push(T::parse(self)?);
        }

        Ok(values)
    }

    pub fn consume(&mut self, value: &Token) -> ParseResult<Positioned<Token>> {
        self.next_if(|current| current == value)
            .map_or_else(|| Err(ParseError::expected_token(value, self.current())), Ok)
    }

    pub fn consume_one_of(&mut self, values: &[Token]) -> ParseResult<Positioned<Token>> {
        self.next_if(|value| values.contains(value))
            .map_or_else(|| Err(ParseError::expected_tokens(values, self.current())), Ok)
    }

    pub fn consume_if<F: Fn(&Token) -> bool>(&mut self, func: F) -> ParseResult<Positioned<Token>> {
        self.next_if(func).map_or_else(|| Err(ParseError::unexpected_token(self.current())), Ok)
    }

    pub fn consume_map<T, F: Fn(&Token) -> Option<T>>(&mut self, func: F) -> ParseResult<Positioned<T>> {
        if let Some(value) = self.peek().and_then(|value| func(&value.value).map(|result| value.span.wrap(result))) {
            self.next();

            Ok(value)
        } else {
            Err(ParseError::unexpected_token(self.current()))
        }
    }

    #[allow(clippy::should_implement_trait, clippy::mem_replace_with_default)]
    pub const fn next(&mut self) -> Option<Positioned<Token>> {
        let Some((first, rest)) = mem::replace(&mut self.tokens, &mut []).split_first_mut() else {
            return None;
        };

        self.tokens = rest;

        Some(mem::replace(first, placeholder()))
    }

    pub const fn peek(&self) -> Option<&Positioned<Token>> {
        self.tokens.first()
    }

    pub fn peek_nth(&self, n: usize) -> Option<&Positioned<Token>> {
        self.tokens.get(n)
    }

    pub fn next_if<F: Fn(&Token) -> bool>(&mut self, func: F) -> Option<Positioned<Token>> {
        if self.peek().is_some_and(|token| func(&token.value)) {
            self.next()
        } else {
            None
        }
    }

    #[must_use]
    pub fn collect(self) -> Vec<Positioned<Token>> {
        self.tokens.iter_mut().map(|token| mem::replace(token, placeholder())).collect()
    }

    pub fn expected_token<T: fmt::Display>(&self, expected: T) -> ParseError {
        let found = self.current();

        ParseError(format!("Expected {expected}, found {}", found.value), found.span)
    }
}

pub trait Parse: Sized {
    fn parse_value<T: AsRef<str>>(value: T) -> ParseResult<Positioned<Self>> {
        let mut tokens = Lexer::lex(value);
        let mut parser = Parser::new(&mut tokens);

        let value = Self::parse(&mut parser)?;

        parser.try_consume(&Token::EOF);

        Ok(value)
    }

    fn parse(parser: &mut Parser) -> ParseResult<Positioned<Self>>;
}

#[cfg(test)]
mod tests {
    use mollie_lexer::Lexer;

    use crate::{Expr, Parse, Parser};

    #[test]
    fn test_node_parsing() {
        let mut tokens = Lexer::lex("Option::Some(value)");
        let mut parser = Parser::new(&mut tokens);
        let expr = Expr::parse(&mut parser);

        println!("{expr:#?}");
    }
}
