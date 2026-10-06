use mollie_lexer::Token;
use mollie_shared::Positioned;

use crate::{Expr, Ident, Parse, ParseResult, Parser, TypePathExpr, TypePathSegment};

#[derive(Debug, Clone, PartialEq, PartialOrd, Hash)]
pub struct NameValue {
    pub name: Positioned<Ident>,
    pub value: Option<Positioned<Expr>>,
}

impl Parse for NameValue {
    fn parse(parser: &mut Parser) -> ParseResult<Positioned<Self>> {
        let name = Ident::parse(parser)?;
        let value = if parser.try_consume(&Token::Colon) {
            Some(Expr::parse(parser)?)
        } else {
            None
        };

        Ok(name
            .span
            .between(value.as_ref().map_or(name.span, |value| value.span))
            .wrap(Self { name, value }))
    }
}

#[derive(Debug, Clone, PartialEq, PartialOrd, Hash)]
pub enum NodeChild {
    Node(NodeExpr),
}

impl NodeChild {
    fn parse_next(parser: &mut Parser) -> ParseResult<Option<Positioned<Self>>> {
        if parser.check_if(Token::is_ident) || parser.check(&Token::Super) {
            let name =
                Ident::parse(parser).or_else(|_| parser.consume_map(|token| if matches!(token, Token::Super) { Some(Ident::new("super")) } else { None }))?;
            let path = TypePathExpr::parse(TypePathSegment::parse_from(name, parser, false)?, parser, false)?;

            Ok(Some(parser.nested(|parser| NodeExpr::parse(path, parser))?.map(Self::Node)))
        } else {
            Ok(None)
        }
    }

}

#[derive(Debug, Clone, PartialEq, PartialOrd, Hash)]
pub struct NodeExpr {
    pub name: Positioned<TypePathExpr>,
    pub properties: Vec<Positioned<NameValue>>,
    pub children: Positioned<Vec<Positioned<NodeChild>>>,
}

impl NodeExpr {
    pub fn parse(name: Positioned<TypePathExpr>, parser: &mut Parser) -> ParseResult<Positioned<Self>> {
        parser.consume(&Token::BraceOpen)?;

        let mut properties = Vec::new();
        let mut last_comma = None;

        // Properties come first, until something starts a child.
        while parser.check_if(Token::is_ident) && !parser.check2_one_of(&[Token::BraceOpen, Token::PathSep, Token::Less]) {
            // Properties are separated by commas: without one, this is an
            // error (nothing else would consume the name).
            if last_comma == Some(false) {
                parser.consume(&Token::Comma)?;
            }

            if parser.check2(&Token::Colon) {
                let name = Ident::parse(parser)?;

                parser.consume(&Token::Colon)?;

                let value = Expr::parse(parser)?;
                let width = name.between(&value);

                properties.push(width.wrap(NameValue { name, value: Some(value) }));
            } else {
                let name = Ident::parse(parser)?;

                properties.push(name.inner_map(|name| NameValue { name, value: None }));
            }

            last_comma = Some(parser.try_consume(&Token::Comma));
        }

        let mut children = Vec::new();

        while let Some(child) = NodeChild::parse_next(parser)? {
            children.push(child);
        }

        let end = parser.consume(&Token::BraceClose)?;

        let children = if children.is_empty() {
            name.span.between(end.span).wrap(children)
        } else {
            children[0].span.between(children[children.len() - 1].span).wrap(children)
        };

        Ok(name.span.between(end.span).wrap(Self {
            name,
            properties,
            children,
        }))
    }
}
