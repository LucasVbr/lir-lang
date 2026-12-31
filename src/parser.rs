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

use crate::ast::{BinOp, Command, Conversion, Expr, Instruction, LogicOp, RelOperator};
use crate::error::Error;
use crate::java;
use crate::lexer::{keyword, lex, Keyword, Token};
use crate::program::Label;
use crate::value::{parse_decimal, Identifier, Value};

/// What a line typed at the prompt is.
#[derive(Debug, Clone, PartialEq)]
pub enum Parsed {
    /// To run at once.
    Command(Command),
    /// To add to the program.
    Line(Label, Instruction),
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
    let tokens = lex(line);
    let Some((first, span)) = tokens.first() else {
        return Err(Error::new("ligne vide"));
    };
    let starts_with_digit = match first {
        Token::Int(_) | Token::Float(_) => true,
        Token::Error(word) => word.chars().next().is_some_and(java::is_digit),
        _ => false,
    };
    if starts_with_digit {
        let label = &line[span.clone()];
        let (keyword, arguments) = split_keyword(line, &tokens[1..])?;
        if !keyword.is_instruction() {
            return Err(unknown_keyword());
        }
        let instruction = parse_instruction(keyword, line, arguments)?;
        let label = Label::parse(label)?;
        return Ok(Parsed::Line(label, instruction));
    }
    let (keyword, arguments) = split_keyword(line, &tokens)?;
    parse_command(keyword, line, arguments).map(Parsed::Command)
}

/// Parses a line of a program file: it must have a label.
pub fn parse_program_line(line: &str) -> Result<(Label, Instruction), Error> {
    match parse_line(line)? {
        Parsed::Line(label, instruction) => Ok((label, instruction)),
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
        Keyword::Lance => Label::parse(text).map(|label| Command::Lance(Some(label))),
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
        Keyword::Vaen => Label::parse(text).map(Instruction::Vaen),
        Keyword::Procedure if text.is_empty() => Err(Error::new("usage procedure <étiquette>")),
        Keyword::Procedure => Label::parse(text).map(Instruction::Procedure),
        Keyword::Entre => match arguments {
            [(Token::Ident(name) | Token::StrIdent(name), _)] => {
                Identifier::new(name).map(Instruction::Entre)
            }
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
    let (target, op, rest) = match arguments {
        [(Token::Ident(name) | Token::StrIdent(name), _), (Token::Eq, _), rest @ ..] => {
            (Identifier::new(name)?, None, rest)
        }
        // `+=` and the like, written together.
        [(Token::Ident(name) | Token::StrIdent(name), _), (op, op_span), (Token::Eq, eq_span), rest @ ..]
            if op_span.end == eq_span.start && compound(op).is_some() =>
        {
            (Identifier::new(name)?, compound(op), rest)
        }
        _ => return Err(usage()),
    };
    if rest.is_empty() {
        return Err(Error::new(EMPTY_EXPRESSION));
    }
    let expr = expression(line, rest)?;
    Ok(match op {
        None => Instruction::Var(target, expr),
        Some(op) => Instruction::Update(target, op, expr),
    })
}

/// The operator of a compound assignment, before its `=`.
fn compound(token: &Token) -> Option<BinOp> {
    Some(match token {
        Token::Plus => BinOp::Add,
        Token::Minus => BinOp::Sub,
        Token::Star => BinOp::Mul,
        Token::Slash => BinOp::Div,
        Token::Percent => BinOp::Rem,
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
    let (vaen, label) = match (vaen, arguments) {
        (Some(vaen), _) => (vaen, raw(line, &arguments[vaen + 1..])),
        // LIR 1 cuts at the last `vaen`, so the label may follow it unspaced.
        (None, [_, .., (Token::Ident(word), _)]) if word.len() > 4 && word.starts_with("vaen") => {
            (arguments.len() - 1, &word[4..])
        }
        _ => return Err(usage()),
    };
    if label.is_empty() {
        return Err(usage());
    }
    let condition = expression(line, &arguments[..vaen])?;
    let label = Label::parse(label)?;
    Ok(Instruction::Si(condition, label))
}

fn no_arguments(text: &str, message: &str) -> Result<(), Error> {
    if text.is_empty() {
        Ok(())
    } else {
        Err(Error::new(message))
    }
}

/// `liste`, or `liste <start>:<end>` with start <= end.
fn parse_liste(text: &str) -> Result<Command, Error> {
    const USAGE: &str = "usage liste <étiquette_début>:<étiquette_fin> \
                         avec <étiquette_début> <= <étiquette_fin> ";
    if text.is_empty() {
        return Ok(Command::Liste(Label::MIN, Label::MAX));
    }
    let parts = split_colons(text);
    if parts.len() < 2 {
        return Err(Error::new(USAGE));
    }
    let (start, end) = (Label::parse(parts[0])?, Label::parse(parts[1])?);
    if start > end {
        return Err(Error::new(USAGE));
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
        Label::parse(parts[0])?,
        Label::parse(parts[1])?,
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
        let parenthesised = expr.delimited_by(just(Token::LParen), just(Token::RParen));
        let atom = choice((integer, decimal, string, boolean, variable, parenthesised));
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
    matches!(word, "vrai" | "faux" | "et" | "ou" | "non") || Conversion::from_word(word).is_some()
}

fn relation<'t, 's: 't>() -> impl Parser<'t, &'t [Token<'s>], RelOperator, Extra<'t, 's>> + Clone {
    select! {
        Token::Lt => RelOperator::Lt,
        Token::Le => RelOperator::Le,
        Token::Gt => RelOperator::Gt,
        Token::Ge => RelOperator::Ge,
        Token::Eq => RelOperator::Eq,
        Token::Ne => RelOperator::Ne,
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
    let (mut depth, mut signs, mut operators) = (0usize, 0usize, 0usize);
    // The comparisons met at each open parenthesis level since the last
    // `et` or `ou`.
    let mut comparisons = vec![0usize];
    let mut previous: Option<&Token> = None;
    for (token, _) in tokens {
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
            Token::LParen => {
                depth += 1;
                comparisons.push(0);
            }
            Token::RParen => {
                depth = depth.saturating_sub(1);
                if comparisons.len() > 1 {
                    comparisons.pop();
                }
            }
            Token::Ident("et" | "ou") => *comparisons.last_mut().expect("never empty") = 0,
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
        previous = Some(token);
        signs = if is_prefix(token) { signs + 1 } else { 0 };
        if depth > MAX_DEPTH || signs > MAX_DEPTH {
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
    let expects_paren = error.expected().any(
        |pattern| matches!(pattern, chumsky::error::RichPattern::Token(t) if **t == Token::RParen),
    );
    match error.found() {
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
                | Token::LParen
                | Token::Ident("et" | "ou")
        )
}

fn is_relation(token: &Token) -> bool {
    matches!(
        token,
        Token::Lt | Token::Le | Token::Gt | Token::Ge | Token::Eq | Token::Ne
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
            Ok(Parsed::Line(label, instruction)) => Ok(format!("{label} {instruction}")),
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
            Ok("Liste(Label(10), Label(20))".into())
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
        assert_eq!(
            error("si $a == $b vaen 10"),
            "opérande attendu après « = » dans « $a == $b »"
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
        assert!(error("affiche $x.5").contains("n'est pas un opérande valide"));
        assert_eq!(error("1.5 affiche 1"), "valeur invalide pour une étiquette");
        let huge = format!("{}.0", "9".repeat(400));
        assert_eq!(
            error(&format!("affiche {huge}")),
            format!("« {huge} » dépasse les limites d'un réel")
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

    #[test]
    fn program_line_of_a_file() {
        assert!(parse_program_line("10 affiche 1").is_ok());
        assert_eq!(
            parse_program_line("affiche 1"),
            Err(Error::new("affiche 1 n'est pas une ligne valide"))
        );
    }
}
