//! Syntax analysis of a whole line.
//!
//! The line is cut by [`lex`]. Its first tokens say what it is: a label and
//! an instruction, or a command typed at the prompt. The arguments of each
//! keyword are then parsed with chumsky: expressions with its Pratt parser,
//! where `* / %` bind tighter than `+ -`, then the comparisons, which do not
//! chain, then `et`, then `ou`; and a sign right before an integer belongs to
//! it (`-2147483648`, `+05`).
//!
//! A variable may hold an integer or a string, so type errors are found when
//! the line runs.

use std::ops::Range;

use chumsky::error::RichReason;
use chumsky::pratt::{infix, left, none};
use chumsky::prelude::*;

use crate::ast::{
    Access, BinOp, Command, Conversion, Expr, Instruction, LogicOp, Place, RelOperator,
};
use crate::error::Error;
use crate::java;
use crate::lexer::{keyword, lex, Keyword, Token};
use crate::program::{Label, Line, Name, Target};
use crate::value::{parse_decimal, Identifier, Value};

/// What a line typed at the prompt is.
#[derive(Debug, Clone, PartialEq)]
pub enum Parsed {
    /// To run at once.
    Command(Command),
    /// To add to the program.
    Line(Label, Line),
    /// A comment typed alone, which does nothing.
    Comment,
}

type Spanned<'s> = (Token<'s>, Range<usize>);

const EMPTY_EXPRESSION: &str = "une expression ne peut être vide";
const TOO_DEEP: &str = "expression trop imbriquée";
const TOO_LONG: &str = "expression trop longue";

/// How deep parentheses and signs may nest.
const MAX_DEPTH: usize = 200;

/// How many operators an expression may hold. Printing, checking and
/// evaluating a tree are recursive, so its depth must stay bounded.
const MAX_OPERATORS: usize = 500;

/// Parses a line typed at the prompt.
pub fn parse_line(line: &str) -> Result<Parsed, Error> {
    let mut tokens = lex(line);
    // `#` comments up to the end of the line, so it is the last token.
    let comment = match tokens.last() {
        Some((Token::Comment(text), _)) => Some(java::trim(text).to_owned()),
        _ => None,
    };
    if comment.is_some() {
        tokens.pop();
    }
    let Some((first, span)) = tokens.first() else {
        return match comment {
            Some(_) => Ok(Parsed::Comment),
            None => Err(Error::new("ligne vide")),
        };
    };
    let starts_with_digit = match first {
        Token::Int(_) | Token::Float(_) => true,
        Token::Error(word) => word.chars().next().is_some_and(java::is_digit),
        _ => false,
    };
    if starts_with_digit {
        let label = &line[span.clone()];
        // `20 boucle: affiche $i` names the line.
        let (name, rest) = match &tokens[1..] {
            [(Token::Ident(word), _), (Token::Colon, _), rest @ ..] => (Some(*word), rest),
            rest => (None, rest),
        };
        let instruction = if rest.is_empty() && comment.is_some() {
            Instruction::Nothing
        } else {
            let (keyword, arguments) = split_keyword(line, rest)?;
            if !keyword.is_instruction() {
                return Err(unknown_keyword());
            }
            parse_instruction(keyword, line, arguments)?
        };
        let label = Label::parse(label)?;
        let name = name.map(Name::parse).transpose()?;
        let line = Line {
            name,
            instruction,
            comment,
        };
        return Ok(Parsed::Line(label, line));
    }
    let (keyword, arguments) = split_keyword(line, &tokens)?;
    parse_command(keyword, line, arguments).map(Parsed::Command)
}

/// Parses a line of a program file: it must have a label.
/// `None` for a line with only a comment.
pub fn parse_program_line(line: &str) -> Result<Option<(Label, Line)>, Error> {
    match parse_line(line)? {
        Parsed::Line(label, program_line) => Ok(Some((label, program_line))),
        Parsed::Comment => Ok(None),
        Parsed::Command(_) => Err(Error::new(format!("{line} n'est pas une ligne valide"))),
    }
}

/// The keyword at the start of `tokens`, and the tokens after it.
fn split_keyword<'t, 's>(
    _line: &str,
    tokens: &'t [Spanned<'s>],
) -> Result<(Keyword, &'t [Spanned<'s>]), Error> {
    match tokens.first() {
        None => Err(Error::new("ligne vide")),
        Some((Token::Ident(word), _)) => {
            let keyword = keyword(word).ok_or_else(unknown_keyword)?;
            Ok((keyword, &tokens[1..]))
        }
        Some(_) => Err(unknown_keyword()),
    }
}

fn unknown_keyword() -> Error {
    Error::new("mot clé inconnu")
}

/// The text of some tokens, from the first to the last.
fn raw<'l>(line: &'l str, tokens: &[Spanned]) -> &'l str {
    match (tokens.first(), tokens.last()) {
        (Some((_, first)), Some((_, last))) => &line[first.start..last.end],
        _ => "",
    }
}

/// Parses the arguments of a command typed at the prompt.
fn parse_command(keyword: Keyword, line: &str, arguments: &[Spanned]) -> Result<Command, Error> {
    let text = raw(line, arguments);
    match keyword {
        Keyword::Debut => {
            no_arguments(text, "la commande debut n'a pas d'arguments")?;
            Ok(Command::Debut)
        }
        Keyword::Defs => {
            no_arguments(text, "la commande defs n'a pas d'arguments")?;
            Ok(Command::Defs)
        }
        Keyword::Fin => {
            no_arguments(text, "la commande fin n'a pas d'arguments")?;
            Ok(Command::Fin)
        }
        Keyword::Lance if text.is_empty() => Ok(Command::Lance(None)),
        Keyword::Lance => Target::parse(text).map(|target| Command::Lance(Some(target))),
        Keyword::Liste => parse_liste(text),
        Keyword::Efface => parse_efface(text),
        Keyword::Charge => {
            if text.is_empty() || !text.ends_with(".lir") {
                return Err(Error::new(format!("\t{text} n'est pas un chemin valide")));
            }
            Ok(Command::Charge(text.to_owned()))
        }
        Keyword::Sauve => {
            if text.is_empty() || !text.ends_with(".lir") {
                return Err(Error::new("usage sauve <chemin_et_nom_du_fichier>.lir"));
            }
            Ok(Command::Sauve(text.to_owned()))
        }
        _ => parse_instruction(keyword, line, arguments).map(Command::Instruction),
    }
}

/// Parses the arguments of an instruction.
fn parse_instruction(
    keyword: Keyword,
    line: &str,
    arguments: &[Spanned],
) -> Result<Instruction, Error> {
    let text = raw(line, arguments);
    match keyword {
        Keyword::Affiche => {
            if arguments.is_empty() {
                return Ok(Instruction::Affiche(None));
            }
            expression(line, arguments).map(|expr| Instruction::Affiche(Some(expr)))
        }
        Keyword::Var => parse_var(line, arguments),
        Keyword::Stop => {
            no_arguments(text, "l'instruction stop n'a pas d'arguments")?;
            Ok(Instruction::Stop)
        }
        Keyword::Retour => {
            no_arguments(text, "l'instruction retour n'a pas d'arguments")?;
            Ok(Instruction::Retour)
        }
        Keyword::Vaen if text.is_empty() => Err(Error::new("usage vaen <étiquette>")),
        Keyword::Vaen => Target::parse(text).map(Instruction::Vaen),
        Keyword::Procedure if text.is_empty() => Err(Error::new("usage procedure <étiquette>")),
        Keyword::Procedure => Target::parse(text).map(Instruction::Procedure),
        Keyword::Entre => match parse_place(line, arguments) {
            Some((place, used)) if used == arguments.len() => place.map(Instruction::Entre),
            _ => Err(Error::new("usage entre <identificateur>")),
        },
        Keyword::Si => parse_si(line, arguments),
        Keyword::Charge
        | Keyword::Debut
        | Keyword::Defs
        | Keyword::Efface
        | Keyword::Fin
        | Keyword::Lance
        | Keyword::Liste
        | Keyword::Sauve => Err(unknown_keyword()),
    }
}

/// `var <identifier> = <expression>`.
fn parse_var(line: &str, arguments: &[Spanned]) -> Result<Instruction, Error> {
    let usage = || Error::new("usage var <identificateur> = <expression>");
    let Some((target, used)) = parse_place(line, arguments) else {
        return Err(usage());
    };
    let (op, rest) = match &arguments[used..] {
        [(Token::Eq, _), rest @ ..] => (None, rest),
        // `+=` and the like, written together.
        [(op, op_span), (Token::Eq, eq_span), rest @ ..]
            if op_span.end == eq_span.start && compound(op).is_some() =>
        {
            (compound(op), rest)
        }
        _ => return Err(usage()),
    };
    let target = target?;
    if rest.is_empty() {
        return Err(Error::new(EMPTY_EXPRESSION));
    }
    let expr = expression(line, rest)?;
    Ok(match op {
        None => Instruction::Var(target, expr),
        Some(op) => Instruction::Update(target, op, expr),
    })
}

/// The place that starts `arguments`, a variable then indices in brackets,
/// with the number of tokens it takes; `None` when they do not start with
/// one. An index that does not parse is an error.
fn parse_place(line: &str, arguments: &[Spanned]) -> Option<(Result<Place, Error>, usize)> {
    let [(Token::Ident(name) | Token::StrIdent(name), _), ..] = arguments else {
        return None;
    };
    // Each step: the tokens of an index, or the name of a field.
    let mut steps: Vec<Result<&[Spanned], Option<&str>>> = Vec::new();
    let mut used = 1;
    loop {
        match arguments.get(used) {
            Some((Token::LBracket, _)) => {
                let mut depth = 0usize;
                let close = arguments[used..].iter().position(|(token, _)| {
                    match token {
                        Token::LBracket => depth += 1,
                        Token::RBracket => depth -= 1,
                        _ => {}
                    }
                    depth == 0
                })? + used;
                steps.push(Ok(&arguments[used + 1..close]));
                used = close + 1;
            }
            Some((Token::Dot, _)) => match arguments.get(used + 1) {
                Some((Token::Ident(field), _)) => {
                    steps.push(Err(Some(field)));
                    used += 2;
                }
                // `$e.2`: the word after the dot is not a name.
                Some((Token::Int(_) | Token::Float(_) | Token::Error(_), _)) => {
                    steps.push(Err(None));
                    used += 2;
                }
                _ => {
                    steps.push(Err(None));
                    used += 1;
                }
            },
            _ => break,
        }
    }
    let text = raw(line, &arguments[..used]);
    let place = Identifier::new(name).and_then(|name| {
        let indices = steps
            .into_iter()
            .map(|step| match step {
                Ok([]) => Err(Error::new(EMPTY_EXPRESSION)),
                Ok(group) => expression(line, group).map(Access::Index),
                Err(Some(field)) => Ok(Access::Field(field.to_owned())),
                Err(None) => Err(missing_field_name(text)),
            })
            .collect::<Result<_, _>>()?;
        Ok(Place { name, indices })
    });
    Some((place, used))
}

fn missing_field_name(text: &str) -> Error {
    Error::new(format!("nom de champ attendu après « . » dans « {text} »"))
}

/// The operator of a compound assignment, before its `=`.
fn compound(token: &Token) -> Option<BinOp> {
    Some(match token {
        Token::Plus => BinOp::Add,
        Token::Minus => BinOp::Sub,
        Token::Star => BinOp::Mul,
        Token::Slash => BinOp::Div,
        Token::Percent => BinOp::Rem,
        Token::At => BinOp::Concat,
        _ => return None,
    })
}

/// `si <expression> vaen <label>`, cut at the last `vaen`: the condition is
/// checked before the label. Its type is checked when the line runs.
fn parse_si(line: &str, arguments: &[Spanned]) -> Result<Instruction, Error> {
    let usage = || Error::new("usage si <expression_booléenne> vaen <étiquette>");
    let vaen = arguments
        .iter()
        .rposition(|(token, _)| *token == Token::Ident("vaen"))
        .filter(|&i| i > 0);
    let (vaen, label, glued) = match (vaen, arguments) {
        (Some(vaen), _) => (vaen, raw(line, &arguments[vaen + 1..]), false),
        // LIR 1 cuts at the last `vaen`, so the label may follow it unspaced:
        // a number only, since a glued name is more likely a typo.
        (None, [_, .., (Token::Ident(word), _)]) if word.len() > 4 && word.starts_with("vaen") => {
            (arguments.len() - 1, &word[4..], true)
        }
        _ => return Err(usage()),
    };
    if label.is_empty() {
        return Err(usage());
    }
    let condition = expression(line, &arguments[..vaen])?;
    let target = if glued {
        Label::parse(label).map(Target::Line)?
    } else {
        Target::parse(label)?
    };
    Ok(Instruction::Si(condition, target))
}

fn no_arguments(text: &str, message: &str) -> Result<(), Error> {
    if text.is_empty() {
        Ok(())
    } else {
        Err(Error::new(message))
    }
}

/// `liste`, or `liste <start>:<end>` with start <= end.
/// The error of `liste` with its ends in the wrong order, or malformed.
pub const LISTE_USAGE: &str = "usage liste <étiquette_début>:<étiquette_fin> \
                               avec <étiquette_début> <= <étiquette_fin> ";

fn parse_liste(text: &str) -> Result<Command, Error> {
    const USAGE: &str = LISTE_USAGE;
    if text.is_empty() {
        return Ok(Command::Liste(
            Target::Line(Label::MIN),
            Target::Line(Label::MAX),
        ));
    }
    let parts = split_colons(text);
    if parts.len() < 2 {
        return Err(Error::new(USAGE));
    }
    let (start, end) = (Target::parse(parts[0])?, Target::parse(parts[1])?);
    // Names are checked when they are looked up.
    if let (Target::Line(start), Target::Line(end)) = (&start, &end) {
        if start > end {
            return Err(Error::new(USAGE));
        }
    }
    Ok(Command::Liste(start, end))
}

/// `efface <start>:<end>`. A start after the end is an error when it runs.
fn parse_efface(text: &str) -> Result<Command, Error> {
    let parts = split_colons(text);
    if parts.len() != 2 {
        return Err(Error::new("usage efface <étiquette_début>:<étiquette_fin>"));
    }
    Ok(Command::Efface(
        Target::parse(parts[0])?,
        Target::parse(parts[1])?,
    ))
}

/// Java's `split(":")`: the text when there is no colon, otherwise the
/// parts without the empty ones at the end.
fn split_colons(text: &str) -> Vec<&str> {
    if !text.contains(':') {
        return vec![text];
    }
    let mut parts: Vec<&str> = text.split(':').collect();
    while parts.last() == Some(&"") {
        parts.pop();
    }
    parts
}

type Extra<'t, 's> = extra::Err<Rich<'t, Token<'s>>>;

/// The parser of an expression.
fn expr_parser<'t, 's: 't>() -> impl Parser<'t, &'t [Token<'s>], Expr, Extra<'t, 's>> + Clone {
    recursive(|expr| {
        let sign = select! { Token::Minus => "-", Token::Plus => "+" };
        let integer = sign
            .or_not()
            .then(select! { Token::Int(digits) => digits })
            .try_map(|(sign, digits), span| {
                let text = format!("{}{digits}", sign.unwrap_or(""));
                java::parse_int(&text)
                    .map(|n| Expr::Literal(Value::Int(n)))
                    .ok_or_else(|| {
                        Rich::custom(span, format!("« {text} » dépasse les limites d'un entier"))
                    })
            });
        let decimal = sign
            .or_not()
            .then(select! { Token::Float(digits) => digits })
            .try_map(|(sign, digits), span| {
                let text = format!("{}{digits}", sign.unwrap_or(""));
                parse_decimal(&text)
                    .map(|x| Expr::Literal(Value::Float(x)))
                    .ok_or_else(|| {
                        Rich::custom(span, format!("« {text} » dépasse les limites d'un réel"))
                    })
            });
        let string = select! { Token::Str(text) => text }.try_map(|text, span| {
            Value::string(text)
                .map(Expr::Literal)
                .map_err(|e| Rich::custom(span, e.message()))
        });
        let boolean = select! {
            Token::Ident("vrai") => Expr::Literal(Value::Bool(true)),
            Token::Ident("faux") => Expr::Literal(Value::Bool(false)),
        };
        // A plain word is not a variable: its error suggests the `$`.
        let variable = select! {
            Token::Ident(name) if !is_reserved(name) => Identifier::new(name),
            Token::StrIdent(name) => Identifier::new(name),
        }
        .try_map(|id, span| {
            id.map(Expr::Variable)
                .map_err(|e| Rich::custom(span, e.message()))
        });
        let parenthesised = expr
            .clone()
            .delimited_by(just(Token::LParen), just(Token::RParen));
        let array = expr
            .clone()
            .separated_by(just(Token::Comma))
            .collect::<Vec<_>>()
            .delimited_by(just(Token::LBracket), just(Token::RBracket))
            .map(Expr::Array);
        // The precheck has made sure of each entry's form.
        let entry = select! {
            Token::Ident(name) => name.to_owned(),
            Token::Str(name) => name,
        }
        .then_ignore(just(Token::Colon))
        .then(expr.clone());
        let object = entry
            .separated_by(just(Token::Comma))
            .collect::<Vec<_>>()
            .delimited_by(just(Token::LBrace), just(Token::RBrace))
            .try_map(|fields: Vec<(String, Expr)>, span| {
                for (i, (name, _)) in fields.iter().enumerate() {
                    if fields[..i].iter().any(|(other, _)| other == name) {
                        return Err(Rich::custom(span, format!("champ {name} écrit deux fois")));
                    }
                }
                Ok(Expr::Object(fields))
            });
        // Indexing and fields are postfix, folded onto the atom: they bind
        // tighter than every prefix operator, so `-$t[0]` is `-($t[0])`.
        let index = expr
            .delimited_by(just(Token::LBracket), just(Token::RBracket))
            .map(Access::Index);
        let field = just(Token::Dot)
            .ignore_then(select! { Token::Ident(name) => name.to_owned() })
            .map(Access::Field);
        let atom = choice((
            integer,
            decimal,
            string,
            boolean,
            variable,
            parenthesised,
            array,
            object,
        ))
        .foldl(
            choice((index, field)).repeated(),
            |base, access| match access {
                Access::Index(index) => Expr::Index {
                    array: Box::new(base),
                    index: Box::new(index),
                },
                Access::Field(name) => Expr::Field {
                    object: Box::new(base),
                    name,
                },
            },
        );
        let unary = recursive(|unary| {
            choice((
                atom,
                just(Token::Minus)
                    .ignore_then(unary.clone())
                    .map(|e| Expr::Neg(Box::new(e))),
                just(Token::Plus).ignore_then(unary.clone()),
                just(Token::Ident("non"))
                    .ignore_then(unary.clone())
                    .map(|e| Expr::Not(Box::new(e))),
                select! { Token::Ident(word) if Conversion::from_word(word).is_some() => word }
                    .then(unary)
                    .map(|(word, e)| {
                        let conversion = Conversion::from_word(word).expect("selected");
                        Expr::Convert(conversion, Box::new(e))
                    }),
            ))
        });
        unary.pratt((
            infix(left(5), just(Token::Star), |l, _, r, _| {
                binary(BinOp::Mul, l, r)
            }),
            infix(left(5), just(Token::Slash), |l, _, r, _| {
                binary(BinOp::Div, l, r)
            }),
            infix(left(5), just(Token::Percent), |l, _, r, _| {
                binary(BinOp::Rem, l, r)
            }),
            infix(left(4), just(Token::Plus), |l, _, r, _| {
                binary(BinOp::Add, l, r)
            }),
            infix(left(4), just(Token::Minus), |l, _, r, _| {
                binary(BinOp::Sub, l, r)
            }),
            infix(left(4), just(Token::At), |l, _, r, _| {
                binary(BinOp::Concat, l, r)
            }),
            infix(none(3), relation(), |l, op, r, _| Expr::Compare {
                op,
                left: Box::new(l),
                right: Box::new(r),
            }),
            infix(left(2), just(Token::Ident("et")), |l, _, r, _| {
                logic(LogicOp::And, l, r)
            }),
            infix(left(1), just(Token::Ident("ou")), |l, _, r, _| {
                logic(LogicOp::Or, l, r)
            }),
        ))
    })
}

fn binary(op: BinOp, left: Expr, right: Expr) -> Expr {
    Expr::Binary {
        op,
        left: Box::new(left),
        right: Box::new(right),
    }
}

fn logic(op: LogicOp, left: Expr, right: Expr) -> Expr {
    Expr::Logic {
        op,
        left: Box::new(left),
        right: Box::new(right),
    }
}

/// The words an expression keeps for itself: they are never variables.
fn is_reserved(word: &str) -> bool {
    matches!(word, "vrai" | "faux" | "et" | "ou" | "non" | "dans")
        || Conversion::from_word(word).is_some()
}

fn relation<'t, 's: 't>() -> impl Parser<'t, &'t [Token<'s>], RelOperator, Extra<'t, 's>> + Clone {
    select! {
        Token::Lt => RelOperator::Lt,
        Token::Le => RelOperator::Le,
        Token::Gt => RelOperator::Gt,
        Token::Ge => RelOperator::Ge,
        Token::Eq => RelOperator::Eq,
        Token::Ne => RelOperator::Ne,
        Token::EqEq => RelOperator::EqEq,
        Token::BangEq => RelOperator::NotEq,
        Token::Ident("dans") => RelOperator::In,
    }
}

/// Parses an expression from its tokens.
fn expression(line: &str, tokens: &[Spanned]) -> Result<Expr, Error> {
    precheck(line, tokens)?;
    let kinds: Vec<Token> = tokens.iter().map(|(token, _)| token.clone()).collect();
    let result = expr_parser()
        .then_ignore(end())
        .parse(&kinds[..])
        .into_result()
        .map_err(|errors| syntax_error(line, tokens, &errors));
    result
}

/// Refuses what the parser should not see: malformed words, nesting deep
/// enough to exhaust the stack, and chained comparisons.
fn precheck(line: &str, tokens: &[Spanned]) -> Result<(), Error> {
    let text = raw(line, tokens);
    let (mut signs, mut operators) = (0usize, 0usize);
    // The open parentheses and brackets, innermost last.
    let mut openers: Vec<&Token> = Vec::new();
    // The comparisons met at each open level since the last `et`, `ou` or
    // comma.
    let mut comparisons = vec![0usize];
    let mut previous: Option<&Token> = None;
    for (i, (token, span)) in tokens.iter().enumerate() {
        match token {
            Token::Error(word) if word.starts_with('"') => {
                return Err(Error::new(format!(
                    "guillemet fermant attendu dans « {text} » \
                     (un guillemet dans une chaîne s'écrit \\\")"
                )));
            }
            Token::Error(word) => {
                return Err(Error::new(format!(
                    "« {word} » n'est pas un opérande valide dans « {text} »{}",
                    comma_hint(word)
                )));
            }
            Token::LParen | Token::LBracket | Token::LBrace => {
                openers.push(token);
                comparisons.push(0);
            }
            Token::RParen | Token::RBracket | Token::RBrace => {
                openers.pop();
                if comparisons.len() > 1 {
                    comparisons.pop();
                }
            }
            // A comma separates the cells of an array or the fields of an
            // object, and nothing else.
            Token::Comma if !matches!(openers.last(), Some(Token::LBracket | Token::LBrace)) => {
                return Err(comma_outside(line, text, tokens, i, span));
            }
            Token::Dot if !matches!(tokens.get(i + 1), Some((Token::Ident(_), _))) => {
                return Err(missing_field_name(text));
            }
            Token::Comma | Token::Ident("et" | "ou") => {
                *comparisons.last_mut().expect("never empty") = 0
            }
            // Right after an operator, as in `==`, the parser reports a
            // missing operand instead.
            token if is_relation(token) && !previous.is_some_and(is_operator) => {
                let count = comparisons.last_mut().expect("never empty");
                *count += 1;
                if *count > 1 {
                    return Err(Error::new(format!(
                        "comparaisons enchaînées dans « {text} » : reliez-les avec et"
                    )));
                }
            }
            _ => {}
        }
        // After `{`, or a comma between fields: `name: value`, or the `}`
        // of an empty object.
        if matches!(token, Token::LBrace | Token::Comma) && openers.last() == Some(&&Token::LBrace)
        {
            let entry = match (tokens.get(i + 1), tokens.get(i + 2)) {
                (Some((Token::Ident(_) | Token::Str(_), _)), Some((Token::Colon, _))) => true,
                (Some((Token::RBrace, _)), _) => *token == Token::LBrace,
                _ => false,
            };
            if !entry {
                return Err(Error::new(format!(
                    "champ attendu : nom: valeur, dans « {text} »"
                )));
            }
        }
        previous = Some(token);
        signs = if is_prefix(token) { signs + 1 } else { 0 };
        if openers.len() > MAX_DEPTH || signs > MAX_DEPTH {
            return Err(Error::new(TOO_DEEP));
        }
        if is_relation(token)
            || matches!(
                token,
                Token::Plus
                    | Token::Minus
                    | Token::Star
                    | Token::Slash
                    | Token::Percent
                    | Token::At
                    | Token::Ident("et" | "ou")
            )
        {
            operators += 1;
            if operators > MAX_OPERATORS {
                return Err(Error::new(TOO_LONG));
            }
        }
    }
    Ok(())
}

/// The error of a comma outside an array. Between two numbers it touches,
/// as in `3,5`, it is LIR 1's message, with a hint for a decimal.
fn comma_outside(
    line: &str,
    text: &str,
    tokens: &[Spanned],
    i: usize,
    span: &std::ops::Range<usize>,
) -> Error {
    let number = |token: &Token| matches!(token, Token::Int(_) | Token::Float(_));
    if let (Some((before, before_span)), Some((after, after_span))) = (
        i.checked_sub(1).and_then(|j| tokens.get(j)),
        tokens.get(i + 1),
    ) {
        if number(before)
            && number(after)
            && before_span.end == span.start
            && span.end == after_span.start
        {
            let word = &line[before_span.start..after_span.end];
            return Error::new(format!(
                "« {word} » n'est pas un opérande valide dans « {text} »{}",
                comma_hint(word)
            ));
        }
    }
    Error::new(format!("virgule hors d'un tableau dans « {text} »"))
}

/// One readable message for the first error of the parser.
fn syntax_error(line: &str, tokens: &[Spanned], errors: &[Rich<Token>]) -> Error {
    let text = raw(line, tokens);
    let Some(error) = errors.first() else {
        return Error::new(format!("expression invalide « {text} »"));
    };
    if let RichReason::Custom(message) = error.reason() {
        return Error::new(message.clone());
    }
    let at = error.span().start;
    let token_text = |i: usize| &line[tokens[i].1.clone()];
    let expects = |closer: Token| {
        error.expected().any(
            |pattern| matches!(pattern, chumsky::error::RichPattern::Token(t) if **t == closer),
        )
    };
    let (expects_paren, expects_bracket) = (expects(Token::RParen), expects(Token::RBracket));
    match error.found() {
        None if expects_bracket => Error::new(format!("crochet fermant attendu dans « {text} »")),
        None if expects(Token::RBrace) => {
            Error::new(format!("accolade fermante attendue dans « {text} »"))
        }
        None if expects_paren => {
            Error::new(format!("parenthèse fermante attendue dans « {text} »"))
        }
        None if at > 0 => Error::new(format!(
            "opérande attendu après « {} » dans « {text} »",
            token_text(at - 1)
        )),
        None => Error::new(format!("expression incomplète dans « {text} »")),
        Some(_) if at > 0 && is_operator(&tokens[at - 1].0) => Error::new(format!(
            "opérande attendu après « {} » dans « {text} »",
            token_text(at - 1)
        )),
        Some(_) => Error::new(format!("« {} » inattendu dans « {text} »", token_text(at))),
    }
}

/// For a decimal written with a comma, such as `3,5`, the same number with
/// a point.
fn comma_hint(word: &str) -> String {
    let fixed = word.replacen(',', ".", 1);
    let unsigned = fixed.strip_prefix(['+', '-']).unwrap_or(&fixed);
    if word.contains(',') && crate::value::is_decimal(unsigned) {
        format!(" (un réel s'écrit avec un point : {fixed})")
    } else {
        String::new()
    }
}

fn is_operator(token: &Token) -> bool {
    is_prefix(token)
        || is_relation(token)
        || matches!(
            token,
            Token::Plus
                | Token::Minus
                | Token::Star
                | Token::Slash
                | Token::Percent
                | Token::At
                | Token::LParen
                | Token::LBracket
                | Token::LBrace
                | Token::Colon
                | Token::Comma
                | Token::Ident("et" | "ou")
        )
}

fn is_relation(token: &Token) -> bool {
    matches!(
        token,
        Token::Lt
            | Token::Le
            | Token::Gt
            | Token::Ge
            | Token::Eq
            | Token::Ne
            | Token::EqEq
            | Token::BangEq
            | Token::Ident("dans")
    )
}

/// A token that may start a unary operation, which recurses.
fn is_prefix(token: &Token) -> bool {
    match token {
        Token::Plus | Token::Minus => true,
        Token::Ident(word) => *word == "non" || Conversion::from_word(word).is_some(),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::error::Error;

    /// The parsed line printed back, or the error message.
    fn parse(line: &str) -> Result<String, String> {
        match parse_line(line) {
            Ok(Parsed::Line(label, line)) => Ok(line.text(label).trim_end().to_owned()),
            Ok(Parsed::Comment) => Ok("Comment".to_owned()),
            Ok(Parsed::Command(Command::Instruction(instruction))) => Ok(instruction.to_string()),
            Ok(Parsed::Command(command)) => Ok(format!("{command:?}")),
            Err(error) => Err(error.message().to_owned()),
        }
    }

    fn error(line: &str) -> String {
        parse(line).expect_err(line)
    }

    /// Prints back as written.
    fn same(line: &str) {
        assert_eq!(parse(line), Ok(line.to_owned()));
    }

    #[test]
    fn precedence_and_associativity() {
        same("affiche 1 + 2 * 3");
        same("affiche (1 + 2) * 3");
        same("affiche 10 - 4 - 3");
        same("affiche 10 - (4 - 3)");
        assert_eq!(
            parse("affiche 1+2*3%4/5"),
            Ok("affiche 1 + 2 * 3 % 4 / 5".into())
        );
        assert_eq!(parse("affiche (($a))"), Ok("affiche $a".into()));
        same("affiche \"a\" + (1 + 2)");
        same("affiche 1 + 2 + \"a\"");
    }

    #[test]
    fn signs_on_literals() {
        let Ok(Parsed::Command(Command::Instruction(Instruction::Var(_, expr)))) =
            parse_line("var $x = -2147483648")
        else {
            panic!("not a var");
        };
        assert_eq!(expr, Expr::Literal(Value::Int(i32::MIN)));
        assert_eq!(parse("affiche +05"), Ok("affiche 5".into()));
        assert_eq!(parse("affiche 5--3"), Ok("affiche 5 - -3".into()));
        assert_eq!(parse("affiche -($a)"), Ok("affiche -$a".into()));
        same("affiche -($a + 1)");
        same("affiche 2 * -$a");
    }

    #[test]
    fn variables_start_with_a_dollar() {
        same("var $affiche = 3");
        same("si $fin < 2 vaen 10");
        same("entre $nom");
        let suggestion = "x n'est pas une variable : une variable commence par $ (écrire $x)";
        assert_eq!(error("var x = 5"), suggestion);
        assert_eq!(error("affiche x + 1"), suggestion);
        assert_eq!(error("entre x"), suggestion);
        assert_eq!(error("si x < 2 vaen 10"), suggestion);
        assert_eq!(
            error("affiche $2"),
            "« $2 » n'est pas un opérande valide dans « $2 »"
        );
    }

    #[test]
    fn types_are_checked_when_the_line_runs() {
        // Variables may hold either type, so these parse.
        same("affiche \"a\" - 1");
        same("affiche -$s");
        same("var $x = \"a\" + 1");
        same("si $s = 3 vaen 10");
    }

    #[test]
    fn typede_entier_and_chaine_are_prefix_operators() {
        same("affiche typede $x");
        same("var $n = entier $s + 1");
        same("affiche chaine ($a + 1)");
        same("si typede $x = \"entier\" vaen 50");
        same("affiche -entier $s");
        assert_eq!(parse("affiche entier($s)"), Ok("affiche entier $s".into()));
        assert_eq!(
            parse("affiche (entier $s) * 2"),
            Ok("affiche entier $s * 2".into())
        );
        assert_eq!(
            error("affiche typede"),
            "opérande attendu après « typede » dans « typede »"
        );
    }

    #[test]
    fn compound_assignment() {
        same("var $x += 1");
        same("var $x -= $y * 2");
        same("10 var $s += \"!\"");
        assert_eq!(parse("var $x*=2+1"), Ok("var $x *= 2 + 1".into()));
        assert_eq!(parse("var $x /= -1"), Ok("var $x /= -1".into()));
        assert_eq!(parse("var $x %=(3)"), Ok("var $x %= 3".into()));
        let usage = "usage var <identificateur> = <expression>";
        assert_eq!(error("var $x + = 1"), usage);
        assert_eq!(error("var $x += "), "une expression ne peut être vide");
        assert_eq!(
            error("var $x =+ "),
            "opérande attendu après « + » dans « + »"
        );
        assert_eq!(
            error("var x += 1"),
            "x n'est pas une variable : une variable commence par $ (écrire $x)"
        );
    }

    #[test]
    fn vaen_may_be_glued_to_its_label() {
        // LIR 1 cuts at the last `vaen`, so a label may follow it unspaced.
        assert_eq!(parse("si $a < $b vaen10"), Ok("si $a < $b vaen 10".into()));
        assert_eq!(
            parse("10 si $a < $b vaen20"),
            Ok("10 si $a < $b vaen 20".into())
        );
    }

    #[test]
    fn program_lines() {
        same("10 var $x = $a * ($b + 1)");
        assert_eq!(error("10 fin"), "mot clé inconnu");
        assert_eq!(error("0 affiche"), "valeur invalide pour une étiquette");
        assert_eq!(error("10 afiche 1"), "mot clé inconnu");
        assert_eq!(error("1x affiche"), "valeur invalide pour une étiquette");
        assert_eq!(error("10"), "ligne vide");
        // The keyword, then the arguments, then the label.
        assert_eq!(
            error("0 var $x"),
            "usage var <identificateur> = <expression>"
        );
    }

    #[test]
    fn commands() {
        assert_eq!(parse("lance"), Ok("Lance(None)".into()));
        assert_eq!(
            parse("liste 10:20"),
            Ok("Liste(Line(Label(10)), Line(Label(20)))".into())
        );
        assert_eq!(
            parse("charge  examples/a b.lir "),
            Ok("Charge(\"examples/a b.lir\")".into())
        );
        same("affiche");
        same("affiche $a = 1");
        assert_eq!(error("Affiche 1"), "mot clé inconnu");
        assert_eq!(error("\"a\""), "mot clé inconnu");
    }

    #[test]
    fn usage_messages() {
        let var = "usage var <identificateur> = <expression>";
        assert_eq!(error("var $x"), var);
        assert_eq!(error("var = 1"), var);
        assert_eq!(error("var \"a\" = \"b\""), var);
        assert_eq!(error("entre"), "usage entre <identificateur>");
        assert_eq!(error("entre $x $y"), "usage entre <identificateur>");
        assert_eq!(
            error("si $a < $b"),
            "usage si <expression_booléenne> vaen <étiquette>"
        );
        assert_eq!(error("vaen"), "usage vaen <étiquette>");
        assert_eq!(error("procedure"), "usage procedure <étiquette>");
        assert_eq!(
            error("efface 10"),
            "usage efface <étiquette_début>:<étiquette_fin>"
        );
        assert!(error("liste 20:10").starts_with("usage liste <étiquette_début>:<étiquette_fin>"));
        assert_eq!(
            error("sauve a.txt"),
            "usage sauve <chemin_et_nom_du_fichier>.lir"
        );
        assert_eq!(error("charge a.txt"), "\ta.txt n'est pas un chemin valide");
        assert_eq!(error("stop 1"), "l'instruction stop n'a pas d'arguments");
        assert_eq!(error("defs 1"), "la commande defs n'a pas d'arguments");
        assert_eq!(error("vaen 0"), "valeur invalide pour une étiquette");
        assert_eq!(error("var $x ="), "une expression ne peut être vide");
    }

    #[test]
    fn syntax_errors() {
        assert_eq!(
            error("affiche $a *"),
            "opérande attendu après « * » dans « $a * »"
        );
        assert_eq!(
            error("affiche ($a + 1"),
            "parenthèse fermante attendue dans « ($a + 1 »"
        );
        assert_eq!(
            error("affiche 2x"),
            "« 2x » n'est pas un opérande valide dans « 2x »"
        );
        same("si $a vaen 10");
        assert_eq!(
            error(r#"affiche "a"b""#),
            r#"guillemet fermant attendu dans « "a"b" » (un guillemet dans une chaîne s'écrit \")"#
        );
        assert_eq!(error(""), "ligne vide");
        assert_eq!(error("   "), "ligne vide");
        assert_eq!(
            error(&format!("var ${} = 1", "a".repeat(26))),
            format!("${} produit un résultat inattendu", "a".repeat(26))
        );
        assert_eq!(
            error(&format!("affiche \"{}\"", "a".repeat(10_001))),
            "longueur maximale d'une chaîne dépassée"
        );
    }

    #[test]
    fn depth_and_length() {
        let deep = format!("affiche {}1{}", "(".repeat(500), ")".repeat(500));
        assert_eq!(error(&deep), "expression trop imbriquée");
        let signs = format!("affiche {}1", "- ".repeat(500));
        assert_eq!(error(&signs), "expression trop imbriquée");
        let long = format!("affiche {}1", "1 + ".repeat(500));
        assert!(parse(&long).is_ok());
        let too_long = format!("affiche {}1", "1 + ".repeat(2500));
        assert_eq!(error(&too_long), "expression trop longue");
        // The binary parses on its main thread, whose stack is 8 MiB; the
        // 2 MiB of a test thread are too few for 200 levels in a debug build.
        let ok = format!("affiche {}1{}", "(".repeat(200), ")".repeat(200));
        let parsed = std::thread::Builder::new()
            .stack_size(8 << 20)
            .spawn(move || parse(&ok).is_ok())
            .unwrap()
            .join()
            .unwrap();
        assert!(parsed);
        let nots = format!("affiche {}vrai", "non ".repeat(300));
        assert_eq!(error(&nots), "expression trop imbriquée");
    }

    #[test]
    fn decimals() {
        same("var $x = 3.5 * -0.25");
        same("affiche reel $n / 2");
        same("var $reel = 1");
        assert_eq!(parse("affiche +2.50"), Ok("affiche 2.5".into()));
        assert_eq!(
            error("affiche 3,5"),
            "« 3,5 » n'est pas un opérande valide dans « 3,5 » (un réel s'écrit avec un point : 3.5)"
        );
        assert_eq!(
            error("affiche $a + 12,75"),
            "« 12,75 » n'est pas un opérande valide dans « $a + 12,75 » \
             (un réel s'écrit avec un point : 12.75)"
        );
        assert_eq!(
            error("affiche 1.5.3"),
            "« 1.5.3 » n'est pas un opérande valide dans « 1.5.3 »"
        );
        assert_eq!(
            error("affiche 3.5x"),
            "« 3.5x » n'est pas un opérande valide dans « 3.5x »"
        );
        assert_eq!(
            error("affiche $x.5"),
            "nom de champ attendu après « . » dans « $x.5 »"
        );
        assert_eq!(error("1.5 affiche 1"), "valeur invalide pour une étiquette");
        let huge = format!("{}.0", "9".repeat(400));
        assert_eq!(
            error(&format!("affiche {huge}")),
            format!("« {huge} » dépasse les limites d'un réel")
        );
    }

    #[test]
    fn objects() {
        same("var $e = {nom: \"Ada\", age: 17}");
        same("affiche $e.nom");
        same("affiche $e[\"nom\"]");
        same("affiche $c[0].notes[1]");
        same("var $e.age += 1");
        same("var $e[\"age\"] = 2");
        same("var $c[0].notes[1] = 2");
        same("entre $e.nom");
        same("affiche champs $e");
        same("affiche taille {}");
        same("var $e = {\"nom de famille\": 1}");
        same("affiche (1 + 2).x");
        same("affiche {a: {b: [1, {c: 2}]}}");
        same("affiche -$e.x");
        same("20 boucle: affiche 1");
        assert!(parse("liste 10:20").is_ok());
    }

    #[test]
    fn object_syntax_errors() {
        assert_eq!(
            error("affiche {nom: 1"),
            "accolade fermante attendue dans « {nom: 1 »"
        );
        assert_eq!(
            error("affiche $e."),
            "nom de champ attendu après « . » dans « $e. »"
        );
        assert_eq!(
            error("affiche $e.2"),
            "nom de champ attendu après « . » dans « $e.2 »"
        );
        assert_eq!(
            error("affiche {nom 1}"),
            "champ attendu : nom: valeur, dans « {nom 1} »"
        );
        assert_eq!(
            error("affiche {: 1}"),
            "champ attendu : nom: valeur, dans « {: 1} »"
        );
        assert_eq!(error("affiche {a: 1, a: 2}"), "champ a écrit deux fois");
        assert_eq!(
            error("affiche 3,5"),
            "« 3,5 » n'est pas un opérande valide dans « 3,5 » (un réel s'écrit avec un point : 3.5)"
        );
    }

    #[test]
    fn comments() {
        same("20 var $i = 1 # un tour");
        same("10 # Saisie");
        same("10 saisie: # Saisie");
        same("20 affiche \"a # b\"");
        assert_eq!(parse("# note"), Ok("Comment".to_owned()));
        assert_eq!(parse("affiche 1 # x"), Ok("affiche 1".to_owned()));
        assert_eq!(
            parse("20 affiche 1   # x   "),
            Ok("20 affiche 1 # x".to_owned())
        );
        assert_eq!(error("20 vaen # x"), "usage vaen <étiquette>");
        assert_eq!(error("20"), "ligne vide");
    }

    #[test]
    fn line_names() {
        same("20 boucle: affiche $i");
        same("30 si $i < 10 vaen boucle");
        same("40 procedure affichage");
        same("50 vaen 20");
        same("60 vaen fin");
        assert_eq!(
            parse("20 boucle : affiche $i"),
            Ok("20 boucle: affiche $i".to_owned())
        );
        assert_eq!(
            parse("20 boucle:affiche $i"),
            Ok("20 boucle: affiche $i".to_owned())
        );
        assert!(parse("lance boucle").is_ok());
        assert!(parse("liste debut:fin").is_ok());
        assert!(parse("liste 10:fin").is_ok());
        assert!(parse("efface debut:fin").is_ok());
        assert_eq!(
            error("20 vaen: affiche 1"),
            "valeur invalide pour une étiquette"
        );
        assert_eq!(error("vaen 2x"), "valeur invalide pour une étiquette");
        assert_eq!(
            error(&format!("vaen {}", "a".repeat(26))),
            "valeur invalide pour une étiquette"
        );
        assert_eq!(error("boucle: affiche 1"), "mot clé inconnu");
        assert_eq!(
            error("si $x < 3 vaenboucle"),
            "valeur invalide pour une étiquette"
        );
        same("si $x < 3 vaen 100");
        assert_eq!(
            parse("si $x < 3 vaen100"),
            Ok("si $x < 3 vaen 100".to_owned())
        );
        assert_eq!(
            error("liste 20:10"),
            "usage liste <étiquette_début>:<étiquette_fin> avec <étiquette_début> <= <étiquette_fin> "
        );
    }

    #[test]
    fn double_equals_and_bang_equals() {
        same("si $a == 3 vaen 10");
        same("var $ok = $a != $b");
        same("affiche $a = 1");
        same("affiche $a <> 1");
        assert_eq!(
            error("affiche 1 == 2 == 3"),
            "comparaisons enchaînées dans « 1 == 2 == 3 » : reliez-les avec et"
        );
        assert_eq!(
            error("var $x == 3"),
            "usage var <identificateur> = <expression>"
        );
        assert_eq!(
            error("var $x != 3"),
            "usage var <identificateur> = <expression>"
        );
        assert_eq!(
            error("affiche $a === 1"),
            "opérande attendu après « == » dans « $a === 1 »"
        );
    }

    #[test]
    fn booleans() {
        same("var $m = $age >= 18");
        same("si $a > 0 et $b > 0 ou $c vaen 50");
        same("si $majeur vaen 100");
        same("affiche $a = 3");
        same("affiche non ($age >= 18)");
        same("var $b = ($a < 3) = vrai");
        same("var $et = vrai");
        same("si $s = \"et\" vaen 10");
        same("affiche vrai et (faux ou vrai)");
        assert_eq!(
            parse("affiche non $a>=18"),
            Ok("affiche non $a >= 18".into())
        );
        assert_eq!(
            error("affiche 1 < $x < 5"),
            "comparaisons enchaînées dans « 1 < $x < 5 » : reliez-les avec et"
        );
        assert_eq!(
            error("si 1 < $x <= 5 vaen 10"),
            "comparaisons enchaînées dans « 1 < $x <= 5 » : reliez-les avec et"
        );
        assert_eq!(
            error("affiche vrai et"),
            "opérande attendu après « et » dans « vrai et »"
        );
        assert_eq!(
            error("si vrai"),
            "usage si <expression_booléenne> vaen <étiquette>"
        );
    }

    fn tree(line: &str) -> Expr {
        match parse_line(line) {
            Ok(Parsed::Command(Command::Instruction(Instruction::Affiche(Some(e))))) => e,
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn arrays() {
        same(r#"affiche [1, 2.5, "a, ]", vrai, []]"#);
        assert_eq!(parse("affiche [3,5]"), Ok("affiche [3, 5]".into()));
        same("affiche -$t[0] + taille $t[1][2]");
        let index = |array: Expr, index: Expr| Expr::Index {
            array: Box::new(array),
            index: Box::new(index),
        };
        let t = || Expr::Variable(Identifier::new("$t").unwrap());
        let int = |n| Expr::Literal(Value::Int(n));
        assert_eq!(
            tree("affiche -$t[0] + taille $t[1][2]"),
            Expr::Binary {
                op: BinOp::Add,
                left: Box::new(Expr::Neg(Box::new(index(t(), int(0))))),
                right: Box::new(Expr::Convert(
                    Conversion::Size,
                    Box::new(index(index(t(), int(1)), int(2)))
                )),
            }
        );
        same("affiche ($a + $b)[0]");
        same("affiche [1, 2][0]");
        same("var $g[1][$i + 1] = 0");
        let Ok(Parsed::Command(Command::Instruction(Instruction::Var(place, value)))) =
            parse_line("var $g[1][$i + 1] = 0")
        else {
            panic!("not a var");
        };
        assert_eq!(place.name, Identifier::new("$g").unwrap());
        assert_eq!(place.indices.len(), 2);
        assert_eq!(value, int(0));
        same("var $t[0] += 1");
        assert!(matches!(
            parse_line("var $t[0] += 1"),
            Ok(Parsed::Command(Command::Instruction(Instruction::Update(place, BinOp::Add, _))))
                if place.indices == [Access::Index(int(0))]
        ));
        same("entre $t[2]");
        assert!(matches!(
            parse_line("entre $t[2]"),
            Ok(Parsed::Command(Command::Instruction(Instruction::Entre(place))))
                if place.indices == [Access::Index(int(2))]
        ));
        same("10 var $t = [\"a\", [1.0]]");
        same("affiche $a @ [1] @ [2] + 3");
        assert!(matches!(
            tree("affiche $a @ [1] @ [2] + 3"),
            Expr::Binary { op: BinOp::Add, left, .. }
                if matches!(*left, Expr::Binary { op: BinOp::Concat, .. })
        ));
        same("affiche ($a @ $b)[0]");
        same("var $t @= [$n]");
        same("affiche non (3 dans $t)");
        same("si $x dans [1, 2] vaen 10");
        assert!(matches!(
            tree("affiche 3 dans $t"),
            Expr::Compare {
                op: RelOperator::In,
                ..
            }
        ));
        assert_eq!(
            error("affiche 1 dans $t = vrai"),
            "comparaisons enchaînées dans « 1 dans $t = vrai » : reliez-les avec et"
        );
        assert!(matches!(
            parse_line("var $t @= [$n]"),
            Ok(Parsed::Command(Command::Instruction(Instruction::Update(place, BinOp::Concat, _))))
                if place.indices.is_empty()
        ));
    }

    #[test]
    fn array_syntax_errors() {
        assert_eq!(
            error("affiche 3,5"),
            "« 3,5 » n'est pas un opérande valide dans « 3,5 » (un réel s'écrit avec un point : 3.5)"
        );
        assert_eq!(
            error("affiche 1, 2"),
            "virgule hors d'un tableau dans « 1, 2 »"
        );
        assert_eq!(
            error("affiche [(1, 2)]"),
            "virgule hors d'un tableau dans « [(1, 2)] »"
        );
        assert_eq!(
            error("affiche [1, 2"),
            "crochet fermant attendu dans « [1, 2 »"
        );
        assert_eq!(
            error("affiche [1, ]"),
            "opérande attendu après « , » dans « [1, ] »"
        );
        assert!(error("affiche $t[]").contains("« $t[] »"));
        assert!(error("affiche $t[1, 2]").contains("« $t[1, 2] »"));
        assert_eq!(
            error("var $t[0 = 5"),
            "usage var <identificateur> = <expression>"
        );
        assert_eq!(error("entre $t["), "usage entre <identificateur>");
        let deep = format!("affiche {}1{}", "[".repeat(201), "]".repeat(201));
        assert_eq!(error(&deep), "expression trop imbriquée");
        assert!(parse("affiche [1 < 2, 3 < 4]").is_ok());
        assert_eq!(
            error("affiche [1 < 2 < 3]"),
            "comparaisons enchaînées dans « [1 < 2 < 3] » : reliez-les avec et"
        );
    }

    #[test]
    fn program_line_of_a_file() {
        assert!(parse_program_line("10 affiche 1").is_ok());
        assert_eq!(
            parse_program_line("affiche 1"),
            Err(Error::new("affiche 1 n'est pas une ligne valide"))
        );
    }
}
