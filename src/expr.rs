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
enum Intermediate<'a> {
    Token(token::Token<'a>),
    Expression(ast::Expression),
}
impl<'a> Intermediate<'a> {
    fn printit(expr: &[Self]) {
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
fn interprete(expr: &[Intermediate]) -> ast::Expression {
    let mut expr_copy = expr.to_vec();

    // Convert atoms to expressions
    for i in 0..expr.len() {
        let atom = expr[i].clone();
        if let Intermediate::Token(token::Token { value: tok, .. }) = atom &&
            let token::TokenValue::Label(lv) = tok {
            expr_copy[i] = Intermediate::Expression(
                label_to_atomic_expression(&lv));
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
    
    // What changes did we make
    //Intermediate::printit(expr);
    //Intermediate::printit(&expr_copy);

    if expr_copy.len() == 1 && let Intermediate::Expression(ret_expr) =
        expr_copy[0].clone() {
            return ret_expr;
    }
    ast::Expression::new_literal(69420)
}
fn find_matching_tokens(expr: &[Intermediate], start: usize, 
    opening: token::TokenValue, closing: token::TokenValue) -> 
    Option<(usize, usize)> {
    if let Some(open_pos) = find_tok(expr, opening.clone(), start) {
       let mut close_pos = find_tok(expr, closing.clone(), open_pos + 1)
           .expect("You need a closing pos");
        assert!(close_pos > open_pos);

        // While we have a pair inside
        let mut horizontal_pos = open_pos + 1;
        while let Some(internal_matching) = find_matching_tokens(
            expr, horizontal_pos, opening.clone(), closing.clone()) &&
            internal_matching.0 < close_pos {
            // search horizontally for the next paren pair after the first
            horizontal_pos = internal_matching.1 + 1;
            close_pos = find_tok(expr, closing.clone(), horizontal_pos)
                .expect("You need a matching paren brow");
        }
        return Some((open_pos, close_pos));
    }
    None
}
fn find_tok<'a, 'b>(expr: &'b [Intermediate<'a>], ttok: token::TokenValue,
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

fn parse_line(tokens: &[Intermediate], statements: &mut Vec<ast::Statement>) {
    match (tokens.get(0), tokens.get(1), tokens.get(2)) {
        (
            Some(Intermediate::Token(token::Token {
                value: token::TokenValue::Label(name), ..
            })),
            Some(Intermediate::Token(token::Token {
                value: token::TokenValue::Eql, ..
            })),
            _,
        ) => {
            let lhs = ast::Expression::new_varuse(
                token::utf32_to_arcstr(name.clone()));
            let rhs = interprete(&tokens[3..]);
            statements.push(Statement::Assignment(lhs, rhs));
        },
        (
            Some(Intermediate::Token(token::Token {
                value: token::TokenValue::Label(typename), ..
            })),
            Some(Intermediate::Token(token::Token {
                value: token::TokenValue::Label(name), ..
            })),
            Some(Intermediate::Token(token::Token {
                value: token::TokenValue::Eql, ..
            })),
        ) => {
            let typename = token::utf32_to_arcstr(typename.clone());
            let name = token::utf32_to_arcstr(name.clone());

            let decl = ast::Statement::Declaration(
                ast::Declaration {
                    typename: typename.clone(),
                    name: name.clone(),
            });
            statements.push(decl);

            let lhs = ast::Expression::new_varuse(name);
            let rhs = interprete(&tokens[3..]);
            statements.push(Statement::Assignment(lhs, rhs));
        },
        (
            Some(Intermediate::Token(token::Token {
                value: token::TokenValue::Label(typename), ..
            })),
            Some(Intermediate::Token(token::Token {
                value: token::TokenValue::Label(name), ..
            })),
            _
        ) => {
            statements.push(ast::Statement::Declaration(
                ast::Declaration {
                    typename: token::utf32_to_arcstr(typename.clone()),
                    name: token::utf32_to_arcstr(name.clone()),
            }));
        },
        _ => {
            // We know it is an expression
            statements.push(ast::Statement::Expression(
                interprete(tokens)
            ))
        },
    };
}

fn parse_block<'a>(tokens: &[Intermediate]) -> ast::Statement {
    let mut landmarks = vec![0];
    {
        let mut position = 0;
        while let Some(semi_pos) = find_tok(tokens, token::TokenValue::Semi, 
            position) {
            landmarks.push(semi_pos);
            position = semi_pos + 1;
        }
    };

    let mut statements = Vec::new();
    landmarks.windows(2).map(|w| {
        let (startidx, endidx) = (w[0], w[1]);
        // skip the semicolon
        let startidx = if startidx == 0 { startidx } else { startidx + 1 };
        &tokens[startidx..endidx]
    }).for_each(|line| {
        parse_line(line, &mut statements);
    });
    ast::Statement::Block(statements.into_boxed_slice())
}
pub fn astgen<'a>(tokens: Box<[token::Token<'a>]>) -> ast::Statement {
    let mut block_statements = Vec::new();

    let tokens = tokens.iter().map(|tok| Intermediate::Token(tok.clone()))
        .collect::<Vec<Intermediate>>();

    // I want all of the function declarations
    println!("Finding stuff anyways!");
    let mut position = 0;
    while let Some(decl_name_pos) = tokens.iter().enumerate()
        .position(|(i, tok)| {
            if let Intermediate::Token(token::Token {
                value: token::TokenValue::Label(_), ..
            }) = tok {
                return true && (i >= position);
            }
            false
    }) { 
        position = decl_name_pos + 1;
        if let Some(Intermediate::Token(token::Token {
                value: token::TokenValue::Label(name), ..
            })) = tokens.get(decl_name_pos) &&
            let Some(typename_index) = reladr(decl_name_pos, -1) &&
            let Some(Intermediate::Token(token::Token {
                value: token::TokenValue::Label(typename), ..
            })) = tokens.get(typename_index) &&
            let Some(curly_index) = reladr(decl_name_pos, 1) {
            println!("I found a bonafide function definition");
            if let Some(curlies) = find_matching_tokens(&tokens, curly_index,
                token::TokenValue::LCurly, token::TokenValue::RCurly) {
                // Get the function definition by parsing the block
                let blk = parse_block(&tokens[(curlies.0+1)..curlies.1]);
                let fdef = ast::FunctionDef {
                    decl: ast::Declaration {
                        typename: token::utf32_to_arcstr(typename.clone()),
                        name: token::utf32_to_arcstr(name.clone()),
                    },
                    params: Vec::new().into_boxed_slice(),
                    body: Box::new(blk),
                };
                block_statements.push(Statement::FunctionDef(fdef));
                position = curlies.1 + 1;
            }
        }
    }

    ast::Statement::Block(block_statements.into_boxed_slice())
}
