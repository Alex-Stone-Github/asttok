use crate::token;
use crate::expr;
use crate::ast;

use expr::Intermediate;

fn get_lines<'tokens>(tokens: &'tokens [Intermediate]) 
    -> Vec<&'tokens[Intermediate<'tokens>]> {
    let mut start = 0;
    let mut lines = Vec::new();
    let mut i = 0;
    while i < tokens.len() {
        if let Intermediate::Token(token::Token {
                value: tok, ..
            }) = tokens[i].clone() {
            match tok {
                token::TokenValue::Semi => {
                    // This is a basic line
                    lines.push(&tokens[start..i]);
                    start = i + 1;
                },
                token::TokenValue::LCurly => {
                    // This is an opening curly
                    let parens = expr::find_matching_tokens(tokens, i, 
                        token::TokenValue::LCurly, token::TokenValue::RCurly)
                        .expect("Require closing curly bracket");
                    lines.push(&tokens[start..=parens.1]);
                    start = parens.1 + 1;
                    i = parens.1; // will be advanced anyways
                },
                _ => (),
            };
        }
        i += 1;
    }
    lines
}

fn parse_line(tokens: &[Intermediate], statements: &mut Vec<ast::Statement>) {
    match (tokens.get(0), tokens.get(1), tokens.get(2)) {
        ( // The following is a function declaration
            Some(Intermediate::Token(token::Token {
                value: token::TokenValue::Label(typename), ..
            })),
            Some(Intermediate::Token(token::Token {
                value: token::TokenValue::Label(name), ..
            })),
            Some(Intermediate::Token(token::Token {
                value: token::TokenValue::LParen, ..
            })),
        ) => {
            //println!("This is 100% a function!");

            let parens = expr::find_matching_tokens(tokens, 2,
                token::TokenValue::LParen, token::TokenValue::RParen)
                .expect("Function needs parens for definition");
            //println!("The parens are at {} and {}", parens.0, parens.1);

            let curlies = expr::find_matching_tokens(tokens, parens.1 + 1, 
                token::TokenValue::LCurly, token::TokenValue::RCurly)
                .expect("Function needs curlies");
            //println!("The curlies are at {} and {}", curlies.0, curlies.1);

            let blk = parse_block(&tokens[(curlies.0+1)..curlies.1]);
            let fdef = ast::FunctionDef {
                decl: ast::Declaration {
                    typename: token::utf32_to_arcstr(typename.clone()),
                    name: token::utf32_to_arcstr(name.clone()),
                },
                params: Vec::new().into_boxed_slice(),
                body: Box::new(blk),
            };
            statements.push(ast::Statement::FunctionDef(fdef));
        },
        ( // The following is a simple assignment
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
            let rhs = expr::interprete(&tokens[2..]);
            statements.push(ast::Statement::Assignment(lhs, rhs));
        },
        ( // The following is a declare and assign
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
            let rhs = expr::interprete(&tokens[3..]);
            statements.push(ast::Statement::Assignment(lhs, rhs));
        },
        ( // The following is a declaration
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
        ( // The following is a return statement
            Some(Intermediate::Token(token::Token {
                value: token::TokenValue::Return, ..
            })), ..
        ) => {
            statements.push(ast::Statement::Return(
                expr::interprete(&tokens[1..]))
            );
        },
        _ => {
            // We know it is an expression
            statements.push(ast::Statement::Expression(
                expr::interprete(tokens)
            ));
        },
    };
}
fn parse_block(tokens: &[Intermediate]) -> ast::Statement {
    let lines = get_lines(tokens);
    let mut statements = Vec::new();

    lines.into_iter().for_each(|line| {
        //println!("Beginning parsing tokens for a line");
        //Intermediate::printit(line);
        let mut tmp_statements = Vec::new();
        parse_line(line, &mut tmp_statements);
        statements.append(&mut tmp_statements);
        //println!("I finished parsing the line");
    });
    ast::Statement::Block(statements.into_boxed_slice())
}


// Basically just an alias
pub fn astgen<'a>(tokens: Box<[token::Token<'a>]>) -> ast::Statement {
    let tokens = tokens.iter().map(|tok| Intermediate::Token(tok.clone()))
        .collect::<Vec<Intermediate>>();
    parse_block(&tokens)
}
