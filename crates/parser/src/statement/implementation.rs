use mollie_lexer::Token;
use mollie_shared::Positioned;

use crate::{Argument, BlockExpr, Ident, Parse, ParseError, ParseResult, Parser, TypePathExpr, ty::Type};

#[derive(Debug, Clone, PartialEq, PartialOrd, Hash)]
pub struct ImplFunction {
    pub name: Positioned<Ident>,
    pub this: Option<Positioned<()>>,
    pub args: Vec<Positioned<Argument>>,
    pub returns: Option<Positioned<Type>>,
    pub body: Positioned<BlockExpr>,
}

impl Parse for ImplFunction {
    fn parse(parser: &mut Parser) -> ParseResult<Positioned<Self>> {
        let start = parser.consume(&Token::Func)?;

        let name = Ident::parse(parser)?;

        parser.consume(&Token::ParenOpen)?;

        let this = parser.consume(&Token::This).ok().map(|v| v.wrap(()));

        if this.is_some() {
            parser.try_consume(&Token::Comma);
        }

        let mut args = Vec::new();

        while !parser.check(&Token::ParenClose) {
            if !args.is_empty() {
                parser.consume(&Token::Comma)?;
            }

            if parser.check(&Token::ParenClose) {
                break;
            }

            args.push(Argument::parse(parser)?);
        }

        parser.consume(&Token::ParenClose)?;

        let returns = if parser.try_consume(&Token::Arrow) {
            Some(Type::parse(parser)?)
        } else {
            None
        };

        let body = BlockExpr::parse(parser)?;

        Ok(start.between(&body).wrap(Self {
            name,
            this,
            args,
            returns,
            body,
        }))
    }
}

#[derive(Debug, Clone, PartialEq, PartialOrd, Hash)]
pub struct Impl {
    pub generics: Vec<Positioned<Ident>>,
    pub trait_name: Option<Positioned<TypePathExpr>>,
    pub target: Positioned<Type>,
    pub functions: Positioned<Vec<Positioned<ImplFunction>>>,
}

impl Parse for Impl {
    fn parse(parser: &mut Parser) -> ParseResult<Positioned<Self>> {
        let start = parser.consume(&Token::Impl)?;

        let generics = if parser.try_consume(&Token::Less) {
            let generics = parser.consume_separated_until(&Token::Comma, &Token::Greater)?;

            parser.consume(&Token::Greater)?;

            generics
        } else {
            Vec::new()
        };

        let target = Type::parse(parser)?;

        let (trait_name, target) = if parser.try_consume(&Token::For) {
            let trait_name = if let Type::Path(ty) = target.value {
                target.span.wrap(ty)
            } else {
                return Err(ParseError::new("expected valid trait name", target.span));
            };

            let target = Type::parse(parser)?;

            (Some(trait_name), target)
        } else {
            (None, target)
        };

        let functions = parser.consume_in(&Token::BraceOpen, &Token::BraceClose)?;

        Ok(start.between(&functions).wrap(Self {
            generics,
            trait_name,
            target,
            functions,
        }))
    }
}
