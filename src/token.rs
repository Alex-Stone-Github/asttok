use std::path;
use std::fs;
use std::rc;


pub fn utf32_to_arcstr(string: Box<[char]>) -> rc::Rc<str> {
    string.iter().collect::<String>().into()
}
pub fn utf32_to_string(string: Box<[char]>) -> String {
    string.into_iter().collect()
}

#[derive(Debug, Clone)]
pub struct Text {
    pub filename: String,
    pub contents: Box<[char]>,

}
impl Text {
    pub fn from_str(string: &str) -> Self {
        let contents = string.chars().collect::<Box<[char]>>();
        let filename = String::from("(No File)");
        Self {
            contents, filename
        }
    }
    pub fn from_file(filepath: impl AsRef<path::Path>) -> Self {
        let text = fs::read_to_string(filepath.as_ref()).expect("Bad path");
        let contents = text.chars().collect::<Box<[char]>>();
        let filename = filepath.as_ref().to_path_buf().into_string()
            .expect("Bad path");
        Self {
            filename,
            contents,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TokenValue {
    Label(Box<[char]>),
    StringLiteral(Box<[char]>),
    LParen, RParen,
    LCurly, RCurly,
    LStraight, RStraight,
    Star, Plus, Minus, Eql, Slash,
    Dot, Semi, Comma,
    If, Return, Else,
}
#[derive(Clone, Debug)]
pub struct Token<'me> {
    pub text_slice: &'me [char],
    pub value: TokenValue,
}
impl<'a> Token<'a> {
    pub fn dbg_fmt(&self) -> String {
        match self.value.clone() {
            TokenValue::LParen => String::from("(LParen)"),
            TokenValue::LCurly => String::from("(LCurly)"),
            TokenValue::LStraight => String::from("(LStraight)"),
            TokenValue::RParen => String::from("(RParen)"),
            TokenValue::RCurly => String::from("(RCurly)"),
            TokenValue::RStraight => String::from("(RStraight)"),
            TokenValue::Dot => String::from("(Dot)"),
            TokenValue::Comma => String::from("(Comma)"),
            TokenValue::Semi => String::from("(Semi)"),
            TokenValue::Label(x) => format!("(L{:?})", utf32_to_string(x)),
            TokenValue::StringLiteral(x) => format!("(S{:?})", 
                utf32_to_string(x)),
            TokenValue::Star => String::from("(*)"),
            TokenValue::Plus => String::from("(+)"),
            TokenValue::Minus => String::from("(-)"),
            TokenValue::Slash => String::from("(/)"),
            TokenValue::Eql => String::from("(=)"),
            TokenValue::Return => String::from("(Return)"),
            TokenValue::If => String::from("(If)"),
            TokenValue::Else => String::from("(Else)"),
        }
    }
}

pub fn tokenize<'text>(text: &'text Text) -> Box<[Token<'text>]> {
    let peek = |position: usize, offset: usize| -> Option<char> {
        let index = position + offset;
        if index >= text.contents.len() {
            return None; 
        }
        Some(text.contents[index])
    };
    let mut tokens = Vec::<Token>::new();
    let mut position = 0;

    while let Some(current) = peek(position, 0) {
        // Whitespace
        if current.is_whitespace() {
            position += 1;
            continue;
        }

        // Easy singlets
        let singlet = match current {
            '(' => Some(TokenValue::LParen),
            ')' => Some(TokenValue::RParen),
            '{' => Some(TokenValue::LCurly),
            '}' => Some(TokenValue::RCurly),
            '.' => Some(TokenValue::Dot),
            ',' => Some(TokenValue::Comma),
            ';' => Some(TokenValue::Semi),
            '*' => Some(TokenValue::Star),
            '/' => Some(TokenValue::Slash),
            '+' => Some(TokenValue::Plus),
            '-' => Some(TokenValue::Minus),
            '=' => Some(TokenValue::Eql),
            _ => None,
        };
        if let Some(singlet) = singlet {
            tokens.push(Token {
                text_slice: &text.contents[position..position+1],
                value: singlet,
            });
            position += 1;
            continue;
        }
        // Do string literals '',
        if current == '\"' {
            let mut string_content = Vec::<char>::new();
            let start_position = position;
            position += 1; // skip the starting "
            while let Some(string_char) = peek(position, 0) {
                if string_char == '\"' {
                    position += 1; // skip the last "
                    break;
                }
                string_content.push(string_char);
                position += 1;
            }
            tokens.push(Token {
                text_slice: &text.contents[start_position..position],
                value: TokenValue::StringLiteral(
                    string_content.into_boxed_slice()),
            });
            continue;
        }

        // Label, int, a, b, 3.3, 3.3f, 
        let mut label_content = Vec::<char>::new();
        let start_position = position;
        while let Some(label_char) = peek(position, 0) {
            let is_stop = |character: char| -> bool {
                character.is_whitespace() ||
                character == ';' ||
                character == '(' ||
                character == ')' ||
                character == '.' ||
                character == ','
            };
            if is_stop(label_char) { 
                break; 
            }
            label_content.push(label_char);
            position += 1;
        }
        let label_content = label_content.into_boxed_slice();
        match label_content.as_ref() {
            &['r', 'e', 't', 'u', 'r', 'n'] => {
                tokens.push(Token {
                    text_slice: &text.contents[start_position..position],
                    value: TokenValue::Return,
                });
            },
            _ => {
                tokens.push(Token {
                    text_slice: &text.contents[start_position..position],
                    value: TokenValue::Label(label_content),
                });
            }
        };
    }
    tokens.into_boxed_slice()
}

