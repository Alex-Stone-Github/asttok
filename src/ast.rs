use std::rc;

// Convert atoms to expressions
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CallKind {
    // Builtins
    Addition,
    Subtraction,
    Multiplication,
    Division,

    // Variable usage
    FunctionCall(rc::Rc<str>),
    VariableUse(rc::Rc<str>),

    // Literals
    Literal(u64),
    StringLiteral(rc::Rc<str>),
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Expression {
    pub kind: CallKind,
    pub args: Box<[Expression]>,
}
impl Expression {
    pub fn new_literal(x: u64) -> Self {
        Self {
            kind: CallKind::Literal(x),
            args: Box::new([]),
        }
    }
    pub fn new_varuse(name: rc::Rc<str>) -> Self {
        Self {
            kind: CallKind::VariableUse(name),
            args: Box::new([]),
        }
    }
    pub fn new_string_literal(x: rc::Rc<str>) -> Self {
        Self {
            kind: CallKind::StringLiteral(x),
            args: Box::new([]),
        }
    }
    pub fn dbg_fmt(&self) -> String {
        let args_str = self.args.iter()
            .map(|arg| arg.dbg_fmt())
            .collect::<Vec<String>>();
        match self.kind.clone() {
            CallKind::StringLiteral(x) => 
                format!("[S'{}']", x),
            CallKind::Literal(x) => 
                format!("[I'{}']", x),
            CallKind::VariableUse(name) =>
                format!("[V'{}']", name),
            CallKind::Addition => 
                format!("[{}]", args_str.join("+")),
            CallKind::Subtraction =>
                format!("[{}]", args_str.join("-")),
            CallKind::Multiplication =>
                format!("[{}]", args_str.join("*")),
            CallKind::Division =>
                format!("[{}]", args_str.join("/")),
            CallKind::FunctionCall(name) =>
                format!("[{}({})]", name, args_str.join(",")),
        }
    }
}
#[derive(Debug, Clone)]
pub struct Declaration {
    pub typename: rc::Rc<str>,
    pub name: rc::Rc<str>,
}
#[derive(Debug, Clone)]
pub struct FunctionDef {
    pub decl: Declaration,
    pub params: Box<[Declaration]>,
    pub body: Box<Statement>, // probably a block
}
#[derive(Debug, Clone)]
pub enum Statement {
    FunctionDef(FunctionDef),

    Declaration(Declaration),
    Assignment(Expression, Expression),
    Expression(Expression),

    // Conditionals
    Return(Expression),

    // Extra
    Block(Box<[Statement]>),
}
impl Statement {
    pub fn dbg_fmt(&self, prefix: &str) -> String {
        let mut output = String::new();
        match self {
            Self::Block(stmnts) => {
                // The start
                output += prefix;
                output += "(Block Start)\n";

                // The line statements
                for stmnt in stmnts {
                    let mut new_prefix = prefix.to_owned();
                    new_prefix += "    ";
                    output += &stmnt.dbg_fmt(&new_prefix);
                }

                // The end
                output += prefix;
                output += "(Block End)\n";
                output
            },
            Self::Declaration(decl) => {
                output += prefix;
                output += &format!("(DECLARE {} {})\n", decl.typename, decl.name);
                output
            },
            Self::Assignment(lhs, rhs) => {
                output += prefix;
                output += &format!("(ASSIGN {} = {})\n", 
                    lhs.dbg_fmt(), rhs.dbg_fmt());
                output
            }
            Self::Expression(expr) => {
                output += prefix;
                output += &format!("(EXPR {})\n", expr.dbg_fmt());
                output
            },
            Self::Return(expr) => {
                output += prefix;
                output += &format!("(RETURN {})\n", expr.dbg_fmt());
                output
            },
            Self::FunctionDef(fdecl) => {
                output += prefix;
                output += &format!("FUNC RET:{} NAME:{}", fdecl.decl.typename, fdecl.decl.name);
                for decl in &fdecl.params {
                    output += prefix;
                    output += "    ";
                    output += &format!("Func param type={} name={}",
                        decl.typename, decl.name);
                    output += "\n"
                }
                output += &fdecl.body.dbg_fmt(prefix);
                output
            },
        }
    }
}


