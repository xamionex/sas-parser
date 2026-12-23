//! Desalinated value/affix expression parser and evaluator shared by the editor and loaders.
//! Grammar: ternary, or/and (||, &&, or, and), comparisons, + - * / %, unary !/not/-,
//! parentheses, numbers, keywords and function calls.

use crate::sidecars::ValueExpr;
use std::collections::BTreeMap;

#[rustfmt::skip]
pub const KNOWN_KEYWORDS: &[&str] = &[
    "lvl", "str", "end", "dex", "will", "mag", "wis", "scalem", "scalew", "eqp", "xhp", "hp", "xmp",
    "mp", "xsp", "sp", "fat", "wds", "cpt", "salt", "gold", "weapon", "mainrank", "element",
    "brand", "nobal", "corrupt", "softcap", "vit", "luck", "vala", "valb", "stamina", "twohanded",
    "fists", "fire", "light", "poison", "holy", "arcane", "dagger", "sword", "hammer", "axe",
    "spear", "halberd", "greatsword", "greathammer", "bow", "crossbow", "staff", "whip", "greataxe",
    "poleaxe", "flintlock", "torch", "wand", "greatscissor", "gunblade", "whipsword", "longsword",
    "chainwhip", "shield", "pistol", "scissor", "greatweap", "sword_class", "berserk_class",
    "macefighter_class", "spear_class", "whip_class", "marksman_class", "true", "false",
];

#[derive(Clone, Debug, PartialEq)]
enum Token {
    Number(f64),
    Ident(String),
    Op(String),
    LParen,
    RParen,
    Comma,
    Question,
    Colon,
    End,
}

fn tokenize(input: &str) -> Result<Vec<Token>, String> {
    let mut tokens = Vec::new();
    let chars: Vec<char> = input.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c.is_whitespace() {
            i += 1;
            continue;
        }
        if c.is_ascii_digit() || (c == '.' && i + 1 < chars.len() && chars[i + 1].is_ascii_digit()) {
            let start = i;
            while i < chars.len() && (chars[i].is_ascii_digit() || chars[i] == '.') {
                i += 1;
            }
            let text: String = chars[start..i].iter().collect();
            tokens.push(Token::Number(
                text.parse::<f64>().map_err(|_| format!("invalid number '{}'", text))?,
            ));
            continue;
        }
        if c.is_alphabetic() || c == '_' {
            let start = i;
            while i < chars.len() && (chars[i].is_alphanumeric() || chars[i] == '_') {
                i += 1;
            }
            let word: String = chars[start..i].iter().collect();
            if word == "and" || word == "or" {
                tokens.push(Token::Op(word));
            } else {
                tokens.push(Token::Ident(word));
            }
            continue;
        }
        let two = if i + 1 < chars.len() {
            Some((chars[i], chars[i + 1]))
        } else {
            None
        };
        if let Some((a, b)) = two {
            let op = match (a, b) {
                ('=', '=') => Some("=="),
                ('!', '=') => Some("!="),
                ('<', '=') => Some("<="),
                ('>', '=') => Some(">="),
                ('&', '&') => Some("and"),
                ('|', '|') => Some("or"),
                _ => None,
            };
            if let Some(op) = op {
                tokens.push(Token::Op(op.to_string()));
                i += 2;
                continue;
            }
        }
        match c {
            '+' | '-' | '*' | '/' | '%' | '<' | '>' | '!' => {
                tokens.push(Token::Op(c.to_string()));
                i += 1;
            }
            '(' => {
                tokens.push(Token::LParen);
                i += 1;
            }
            ')' => {
                tokens.push(Token::RParen);
                i += 1;
            }
            ',' => {
                tokens.push(Token::Comma);
                i += 1;
            }
            '?' => {
                tokens.push(Token::Question);
                i += 1;
            }
            ':' => {
                tokens.push(Token::Colon);
                i += 1;
            }
            _ => return Err(format!("unexpected character '{}'", c)),
        }
    }
    tokens.push(Token::End);
    Ok(tokens)
}

struct Parser {
    tokens: Vec<Token>,
    pos: usize,
}

impl Parser {
    fn peek(&self) -> &Token {
        &self.tokens[self.pos]
    }
    fn peek_op(&self, op: &str) -> bool {
        matches!(self.peek(), Token::Op(value) if value == op)
    }
    fn next(&mut self) -> Token {
        let token = self.tokens[self.pos].clone();
        if self.pos + 1 < self.tokens.len() {
            self.pos += 1;
        }
        token
    }
    fn parse_expr(&mut self) -> Result<ValueExpr, String> {
        self.parse_ternary()
    }
    fn parse_ternary(&mut self) -> Result<ValueExpr, String> {
        let cond = self.parse_or()?;
        if matches!(self.peek(), Token::Question) {
            self.next();
            let then_expr = self.parse_expr()?;
            if !matches!(self.next(), Token::Colon) {
                return Err("expected ':' in ternary".into());
            }
            let else_expr = self.parse_expr()?;
            return Ok(ValueExpr::Ternary {
                cond: Box::new(cond),
                then_expr: Box::new(then_expr),
                else_expr: Box::new(else_expr),
            });
        }
        Ok(cond)
    }
    fn parse_or(&mut self) -> Result<ValueExpr, String> {
        let mut left = self.parse_and()?;
        while self.peek_op("or") {
            self.next();
            let right = self.parse_and()?;
            left = ValueExpr::Binary { op: "or".into(), left: Box::new(left), right: Box::new(right) };
        }
        Ok(left)
    }
    fn parse_and(&mut self) -> Result<ValueExpr, String> {
        let mut left = self.parse_comparison()?;
        while self.peek_op("and") {
            self.next();
            let right = self.parse_comparison()?;
            left = ValueExpr::Binary { op: "and".into(), left: Box::new(left), right: Box::new(right) };
        }
        Ok(left)
    }
    fn parse_comparison(&mut self) -> Result<ValueExpr, String> {
        let mut left = self.parse_add()?;
        for op in ["==", "!=", "<=", ">=", "<", ">"] {
            if self.peek_op(op) {
                self.next();
                let right = self.parse_add()?;
                left = ValueExpr::Binary { op: op.into(), left: Box::new(left), right: Box::new(right) };
                break;
            }
        }
        Ok(left)
    }
    fn parse_add(&mut self) -> Result<ValueExpr, String> {
        let mut left = self.parse_mul()?;
        while self.peek_op("+") || self.peek_op("-") {
            let op = match self.next() { Token::Op(op) => op, _ => unreachable!() };
            let right = self.parse_mul()?;
            left = ValueExpr::Binary { op, left: Box::new(left), right: Box::new(right) };
        }
        Ok(left)
    }
    fn parse_mul(&mut self) -> Result<ValueExpr, String> {
        let mut left = self.parse_unary()?;
        while self.peek_op("*") || self.peek_op("/") || self.peek_op("%") {
            let op = match self.next() { Token::Op(op) => op, _ => unreachable!() };
            let right = self.parse_unary()?;
            left = ValueExpr::Binary { op, left: Box::new(left), right: Box::new(right) };
        }
        Ok(left)
    }
    fn parse_unary(&mut self) -> Result<ValueExpr, String> {
        if self.peek_op("-") || self.peek_op("!") {
            let op = match self.next() { Token::Op(op) => op, _ => unreachable!() };
            let expr = self.parse_unary()?;
            return Ok(ValueExpr::Unary { op, expr: Box::new(expr) });
        }
        if let Token::Ident(name) = self.peek().clone() {
            if name == "not" {
                self.next();
                let expr = self.parse_unary()?;
                return Ok(ValueExpr::Unary { op: "!".into(), expr: Box::new(expr) });
            }
        }
        self.parse_primary()
    }
    fn parse_primary(&mut self) -> Result<ValueExpr, String> {
        match self.next() {
            Token::Number(value) => Ok(ValueExpr::Number { value }),
            Token::Ident(name) if name == "true" || name == "false" => {
                Ok(ValueExpr::Bool { value: name == "true" })
            }
            Token::Ident(name) => {
                if matches!(self.peek(), Token::LParen) {
                    self.next();
                    let mut args = Vec::new();
                    if !matches!(self.peek(), Token::RParen) {
                        loop {
                            args.push(self.parse_expr()?);
                            match self.next() {
                                Token::Comma => continue,
                                Token::RParen => break,
                                _ => return Err("expected ',' or ')'".into()),
                            }
                        }
                    } else {
                        self.next();
                    }
                    Ok(ValueExpr::Call { name, args })
                } else {
                    Ok(ValueExpr::Ident { name })
                }
            }
            Token::LParen => {
                let expr = self.parse_expr()?;
                if !matches!(self.next(), Token::RParen) {
                    return Err("expected ')'".into());
                }
                Ok(expr)
            }
            other => Err(format!("unexpected token {:?}", other)),
        }
    }
}

pub fn parse_value_expr(text: &str) -> Result<ValueExpr, String> {
    let tokens = tokenize(text)?;
    let mut parser = Parser { tokens, pos: 0 };
    let expr = parser.parse_expr()?;
    if !matches!(parser.peek(), Token::End) {
        return Err(format!("unexpected token {:?}", parser.peek()));
    }
    Ok(expr)
}

fn truthy(value: f64) -> bool {
    value != 0.0
}

pub fn eval_value_expr(expr: &ValueExpr, context: &BTreeMap<String, f64>) -> Result<f64, String> {
    match expr {
        ValueExpr::Number { value } => Ok(*value),
        ValueExpr::Bool { value } => Ok(if *value { 1.0 } else { 0.0 }),
        ValueExpr::Str { value } => Err(format!("strings are not numeric: '{}'", value)),
        ValueExpr::Ident { name } => context
            .get(name)
            .copied()
            .ok_or_else(|| format!("unknown keyword '{}'", name)),
        ValueExpr::Unary { op, expr } => {
            let value = eval_value_expr(expr, context)?;
            match op.as_str() {
                "-" => Ok(-value),
                "!" => Ok(if truthy(value) { 0.0 } else { 1.0 }),
                other => Err(format!("unknown unary operator '{}'", other)),
            }
        }
        ValueExpr::Binary { op, left, right } => {
            if op == "and" {
                let l = eval_value_expr(left, context)?;
                if !truthy(l) {
                    return Ok(0.0);
                }
                return Ok(if truthy(eval_value_expr(right, context)?) { 1.0 } else { 0.0 });
            }
            if op == "or" {
                let l = eval_value_expr(left, context)?;
                if truthy(l) {
                    return Ok(1.0);
                }
                return Ok(if truthy(eval_value_expr(right, context)?) { 1.0 } else { 0.0 });
            }
            let l = eval_value_expr(left, context)?;
            let r = eval_value_expr(right, context)?;
            let value = match op.as_str() {
                "+" => l + r,
                "-" => l - r,
                "*" => l * r,
                "/" => {
                    if r == 0.0 {
                        return Err("division by zero".into());
                    }
                    l / r
                }
                "%" => {
                    if r == 0.0 {
                        return Err("division by zero".into());
                    }
                    l % r
                }
                "==" => if l == r { 1.0 } else { 0.0 },
                "!=" => if l != r { 1.0 } else { 0.0 },
                "<" => if l < r { 1.0 } else { 0.0 },
                "<=" => if l <= r { 1.0 } else { 0.0 },
                ">" => if l > r { 1.0 } else { 0.0 },
                ">=" => if l >= r { 1.0 } else { 0.0 },
                other => return Err(format!("unknown operator '{}'", other)),
            };
            Ok(value)
        }
        ValueExpr::Ternary { cond, then_expr, else_expr } => {
            if truthy(eval_value_expr(cond, context)?) {
                eval_value_expr(then_expr, context)
            } else {
                eval_value_expr(else_expr, context)
            }
        }
        ValueExpr::Call { name, args } => {
            let values: Result<Vec<f64>, String> =
                args.iter().map(|arg| eval_value_expr(arg, context)).collect();
            let values = values?;
            let n = |index: usize| {
                values.get(index).copied().ok_or_else(|| format!("{}: missing argument", name))
            };
            match name.as_str() {
                "min" => Ok(n(0)?.min(n(1)?)),
                "max" => Ok(n(0)?.max(n(1)?)),
                "abs" => Ok(n(0)?.abs()),
                "sqrt" => Ok(n(0)?.max(0.0).sqrt()),
                "floor" => Ok(n(0)?.floor()),
                "ceil" => Ok(n(0)?.ceil()),
                "round" => Ok(n(0)?.round()),
                "clamp" => Ok(n(0)?.max(n(1)?).min(n(2)?)),
                "pow" => Ok(n(0)?.powf(n(1)?)),
                other => Err(format!("unknown function '{}'", other)),
            }
        }
    }
}

/// Parse, validate identifiers and evaluate a text expression against a context map.
pub fn evaluate_text(text: &str, context: &BTreeMap<String, f64>) -> Result<f64, String> {
    let expr = parse_value_expr(text)?;
    eval_value_expr(&expr, context)
}

/// Collect identifier keywords used by a parsed expression for editor validation.
pub fn expression_keywords(expr: &ValueExpr, out: &mut Vec<String>) {
    match expr {
        ValueExpr::Ident { name } => {
            if !out.contains(name) {
                out.push(name.clone());
            }
        }
        ValueExpr::Unary { expr, .. } => expression_keywords(expr, out),
        ValueExpr::Binary { left, right, .. } => {
            expression_keywords(left, out);
            expression_keywords(right, out);
        }
        ValueExpr::Ternary { cond, then_expr, else_expr } => {
            expression_keywords(cond, out);
            expression_keywords(then_expr, out);
            expression_keywords(else_expr, out);
        }
        ValueExpr::Call { args, .. } => {
            for arg in args {
                expression_keywords(arg, out);
            }
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ctx() -> BTreeMap<String, f64> {
        let mut context = BTreeMap::new();
        context.insert("lvl".into(), 5.0);
        context.insert("str".into(), 12.0);
        context.insert("str".into(), 12.0);
        context.insert("str".into(), 12.0);
        context.insert("str".into(), 12.0);
        context
    }

    #[test]
    fn parses_and_evaluates_basic_expressions() {
        let context = ctx();
        assert_eq!(evaluate_text("2 + 3 * 4", &context).unwrap(), 14.0);
        assert_eq!(evaluate_text("(2 + 3) * 4", &context).unwrap(), 20.0);
        assert_eq!(evaluate_text("lvl * 2 + 1", &context).unwrap(), 11.0);
        assert_eq!(evaluate_text("lvl >= 5 ? 10 : 20", &context).unwrap(), 10.0);
        assert_eq!(evaluate_text("clamp(str * 2, 0, 20)", &context).unwrap(), 20.0);
        assert_eq!(evaluate_text("not (lvl == 5)", &context).unwrap(), 0.0);
    }

    #[test]
    fn reports_unknown_keyword_and_syntax_errors() {
        let context = ctx();
        assert!(evaluate_text("mystery + 1", &context).unwrap_err().contains("unknown keyword 'mystery'"));
        assert!(evaluate_text("2 +", &context).is_err());
        assert!(evaluate_text("1 / 0", &context).unwrap_err().contains("division by zero"));
        let expr = parse_value_expr("lvl + str").unwrap();
        let mut keywords = Vec::new();
        expression_keywords(&expr, &mut keywords);
        assert_eq!(keywords, vec!["lvl", "str"]);
    }
}
