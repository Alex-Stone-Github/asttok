mod token;
mod ast;
mod expr;


fn main() {
    let text = token::Text::from_file("src/main.c");
    dbg!(&text);
    let tokens = token::tokenize(&text);
    tokens.iter().for_each(|token| {
        print!("{}", token.dbg_fmt());
    });
    println!();

    let stmnt = expr::astgen(tokens);
    print!("{}", stmnt.dbg_fmt(""));
}

