use std::rc;

use crate::ast::Statement;
use crate::token;
use crate::ast;

pub fn reladr(position: usize, offset: isize) -> Option<usize> {
    let (sum, overflowed) = offset.overflowing_add(position as isize);
    if (overflowed) { return None; }
    Some(sum as usize)
}

#[derive(Debug, Clone)]
pub enum Intermediate<'a> {
    Token(token::Token<'a>),
    Expression(ast::Expression),
}
impl<'a> Intermediate<'a> {
    pub fn printit(expr: &[Self]) {
        for int in expr {
            match int {
                Self::Token(tok) => {
                    print!("{}", tok.dbg_fmt());
                },
                Self::Expression(expr) => {
                    print!("{}", expr.dbg_fmt());
                }
            }
        }
        println!();
    }
}

fn reduce_expr<'a>(expr: Vec<Intermediate<'a>>, 
    start: usize, len: usize, 
    new: ast::Expression) -> Vec<Intermediate<'a>> {
    let mut output = Vec::new();

    for i in 0..start {
        output.push(expr[i].clone());
    }
    output.push(Intermediate::Expression(new));
    for i in (start + len)..expr.len() {
        output.push(expr[i].clone());
    }

    output
}

#[test]
fn test_reduction() {
    let original = vec![
        Intermediate::Expression(ast::Expression::new_literal(1)),
        Intermediate::Expression(ast::Expression::new_literal(2)),
        Intermediate::Expression(ast::Expression::new_literal(3)),
        Intermediate::Expression(ast::Expression::new_literal(5)),
    ];
    assert_eq!(
        reduce_expr(original.clone(), 1, 2, ast::Expression::new_literal(4)).len(), 
        3);
    assert_eq!(
        reduce_expr(original.clone(), 1, 3, ast::Expression::new_literal(4)).len(), 
        2);
}

fn label_to_atomic_expression(label_value: &[char]) -> ast::Expression {
    let string: rc::Rc<str> = label_value.iter()
        .copied().collect::<String>()
        .into();
    match string.parse() {
        Ok(integer) => ast::Expression::new_literal(integer),
        Err(..) => ast::Expression::new_varuse(string),
    }
}

// My goal is to find the easiest low hanging fruit, and recursively reduce
// that simple calculation.
pub fn interprete(expr: &[Intermediate]) -> ast::Expression {
    let mut expr_copy = expr.to_vec();

    // Convert atoms to expressions
    for i in 0..expr.len() {
        let atom = expr[i].clone();
        if let Intermediate::Token(token::Token { value: tok, .. }) = 
            atom.clone() && let token::TokenValue::Label(lv) = tok {
            expr_copy[i] = Intermediate::Expression(
                label_to_atomic_expression(&lv));
        }
        if let Intermediate::Token(token::Token { value: tok, ..}) = 
            atom.clone() && let token::TokenValue::StringLiteral(sv) 
                = tok.clone() {
            let sv = sv.iter().collect::<String>().into();
            expr_copy[i] = Intermediate::Expression(
                ast::Expression::new_string_literal(sv),
            );
        }
    }

    // Solve simple parenthesis
    while let Some(parens_pos) = find_matching_tokens(&expr_copy, 0, 
        token::TokenValue::LParen, token::TokenValue::RParen) {
        match expr_copy.get(reladr(parens_pos.0, -1).unwrap()) {
            Some(Intermediate::Expression(ast::Expression {
                kind: ast::CallKind::VariableUse(funcname), ..
            })) => {
                // This is a function call
                let mut landmarks = vec![parens_pos.0];
                let mut position = parens_pos.0 + 1;
                while let Some(comma_pos) = find_tok(&expr_copy, 
                    token::TokenValue::Comma, position) &&
                    comma_pos < parens_pos.1 {
                    landmarks.push(comma_pos);
                    position = comma_pos + 1;
                }
                landmarks.push(parens_pos.1);
                let args = landmarks.windows(2).map(|window| {
                    let (startidx, endidx) = (window[0], window[1]);
                    let interior_expr = &expr_copy[(startidx+1)..(endidx)];
                    interprete(interior_expr)
                }).collect::<Vec<ast::Expression>>();
                let new_expr = ast::Expression {
                    kind: ast::CallKind::FunctionCall(funcname.clone()),
                    args: args.into_boxed_slice()
                };
                expr_copy = reduce_expr(expr_copy, parens_pos.0-1, 
                    parens_pos.1-parens_pos.0+2, new_expr);
            },
            _ => {
                // Then this must just be normal parenthesis
                let interior_expr = &expr_copy[(parens_pos.0+1)..parens_pos.1];
                let new_expr = interprete(interior_expr);
                expr_copy = reduce_expr(expr_copy, parens_pos.0, 
                    parens_pos.1-parens_pos.0+1, new_expr);
            }
        };
    }


    // Perform left binding operations
    while let Some(expr_position) = expr_copy.iter().position(|int| {
            if let Intermediate::Expression(_) = int {
                return true;
            }
            false
        }) && 
        let Intermediate::Expression(operand) = 
            expr_copy[expr_position].clone() &&
        let Some(Intermediate::Token(lbindop)) = 
            expr_copy.get(reladr(expr_position, -1).unwrap()) &&
        matches!(lbindop.value, token::TokenValue::Minus) &&
        let before = expr_copy.get(reladr(expr_position, -2).unwrap()) &&
        (before.is_none() || matches!(before, Some(Intermediate::Token(_)))) {
        // Genuine left binding subtraction
        let new_expr = ast::Expression {
            kind: ast::CallKind::Subtraction,
            args: vec![
                ast::Expression::new_literal(0),
                operand
            ].into_boxed_slice(),
        };
        let minus_adr = reladr(expr_position, -1).unwrap();
        expr_copy = reduce_expr(expr_copy, minus_adr, 2, 
            new_expr);
    }

    // Binary operations
    let transitions = [
        (token::TokenValue::Plus, ast::CallKind::Addition),
        (token::TokenValue::Minus, ast::CallKind::Subtraction),
        (token::TokenValue::Star, ast::CallKind::Multiplication),
        (token::TokenValue::Slash, ast::CallKind::Division),
    ];
    for (optoken, opkind) in transitions {
        while let Some(operator_pos) = expr_copy.iter().position(|int| {
                if let Intermediate::Token(token::Token {value: val, ..}) = 
                    int && *val == optoken {
                    return true;
                }
                false
            }) &&
            let Intermediate::Expression(lhs) = 
                expr_copy[reladr(operator_pos, -1).unwrap()].clone() &&
            let Intermediate::Expression(rhs) =
                expr_copy[reladr(operator_pos, 1).unwrap()].clone() {
            let new_expr = ast::Expression {
                kind: opkind.clone(),
                args: vec![
                    lhs, rhs
                ].into_boxed_slice(),
            };
            expr_copy = reduce_expr(expr_copy, reladr(operator_pos, -1)
                .unwrap(), 3, new_expr);
        }
    }
    
    if expr_copy.len() == 1 && let Intermediate::Expression(ret_expr) =
        expr_copy[0].clone() {
            ret_expr
    } else {
        ast::Expression::new_literal(699942000)
    }
}
pub fn find_matching_tokens(expr: &[Intermediate], start: usize, 
    opening: token::TokenValue, closing: token::TokenValue) -> 
    Option<(usize, usize)> {
    if let Some(open_pos) = find_tok(expr, opening.clone(), start) {
       let mut close_pos = find_tok(expr, closing.clone(), open_pos + 1)?;
        assert!(close_pos > open_pos);

        // While we have a pair inside
        let mut horizontal_pos = open_pos + 1;
        while let Some(internal_matching) = find_matching_tokens(
            expr, horizontal_pos, opening.clone(), closing.clone()) &&
            internal_matching.0 < close_pos {
            // search horizontally for the next paren pair after the first
            horizontal_pos = internal_matching.1 + 1;
            close_pos = find_tok(expr, closing.clone(), horizontal_pos)?;
        }
        return Some((open_pos, close_pos));
    }
    None
}
pub fn find_tok<'a, 'b>(expr: &'b [Intermediate<'a>], ttok: token::TokenValue,
    start: usize) -> Option<usize> {

    if let Some(rel) = expr[start..].iter().position(|int| {
        if let Intermediate::Token(tok) = int && tok.value == ttok {
            return true;
        }
        false
    }) {
        return Some(rel + start);
    }
    None
}

#[test]
fn test_interprete() {
    let text = token::Text::from_str("(2 + ((2 * 4))) + what((-3), the) * the + 4");
    let tokens = token::tokenize(&text);
    let expr = tokens.iter().map(|x| Intermediate::Token(x.clone()))
        .collect::<Vec<Intermediate>>();

    interprete(&expr);
}

