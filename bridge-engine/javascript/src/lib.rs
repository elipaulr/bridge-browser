use bridge_dom::{Document, NodeId, NodeKind};
use std::{collections::HashMap, sync::Arc};

const MAX_SOURCE: usize = 128 * 1024;
const MAX_TOKENS: usize = 20_000;
const MAX_STRING: usize = 64 * 1024;
const MAX_DEPTH: usize = 64;

#[derive(Debug, Clone, PartialEq)]
pub struct Error(pub String);
impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}
impl std::error::Error for Error {}
type Result<T> = std::result::Result<T, Error>;
fn error(message: &str) -> Error {
    Error(message.into())
}

#[derive(Clone, Debug, PartialEq)]
pub enum Token {
    Name(String),
    Number(f64),
    String(String),
    Symbol(String),
    End,
}

pub fn tokenize(source: &str) -> Result<Vec<Token>> {
    if source.len() > MAX_SOURCE {
        return Err(error("JavaScript source limit exceeded"));
    }
    let chars: Vec<char> = source.chars().collect();
    let mut i = 0;
    let mut tokens = vec![];
    while i < chars.len() {
        if tokens.len() >= MAX_TOKENS {
            return Err(error("JavaScript token limit exceeded"));
        }
        let c = chars[i];
        if c.is_whitespace() {
            i += 1;
            continue;
        }
        if c == '/' && chars.get(i + 1) == Some(&'/') {
            i += 2;
            while i < chars.len() && chars[i] != '\n' {
                i += 1;
            }
            continue;
        }
        if c == '/' && chars.get(i + 1) == Some(&'*') {
            i += 2;
            while i + 1 < chars.len() && !(chars[i] == '*' && chars[i + 1] == '/') {
                i += 1;
            }
            if i + 1 >= chars.len() {
                return Err(error("Unterminated comment"));
            }
            i += 2;
            continue;
        }
        if c.is_ascii_alphabetic() || c == '_' || c == '$' {
            let start = i;
            i += 1;
            while i < chars.len()
                && (chars[i].is_ascii_alphanumeric() || chars[i] == '_' || chars[i] == '$')
            {
                i += 1;
            }
            tokens.push(Token::Name(chars[start..i].iter().collect()));
            continue;
        }
        if c.is_ascii_digit() || (c == '.' && chars.get(i + 1).is_some_and(char::is_ascii_digit)) {
            let start = i;
            while i < chars.len() && chars[i].is_ascii_digit() {
                i += 1;
            }
            if chars.get(i) == Some(&'.') {
                i += 1;
                while i < chars.len() && chars[i].is_ascii_digit() {
                    i += 1;
                }
            }
            if chars.get(i).is_some_and(|c| *c == 'e' || *c == 'E') {
                i += 1;
                if chars.get(i).is_some_and(|c| *c == '+' || *c == '-') {
                    i += 1;
                }
                let digits = i;
                while i < chars.len() && chars[i].is_ascii_digit() {
                    i += 1;
                }
                if digits == i {
                    return Err(error("Malformed exponent"));
                }
            }
            let text: String = chars[start..i].iter().collect();
            tokens.push(Token::Number(
                text.parse().map_err(|_| error("Invalid number"))?,
            ));
            continue;
        }
        if c == '\'' || c == '"' {
            let quote = c;
            let mut value = String::new();
            let mut closed = false;
            i += 1;
            while i < chars.len() {
                let ch = chars[i];
                i += 1;
                if ch == quote {
                    closed = true;
                    break;
                }
                if ch == '\n' || ch == '\r' {
                    return Err(error("Unescaped newline in string"));
                }
                if ch == '\\' {
                    let escaped = *chars.get(i).ok_or_else(|| error("Unterminated escape"))?;
                    i += 1;
                    value.push(match escaped {
                        'n' => '\n',
                        'r' => '\r',
                        't' => '\t',
                        '\\' => '\\',
                        '\'' => '\'',
                        '"' => '"',
                        'u' => {
                            let end = i + 4;
                            if end > chars.len() {
                                return Err(error("Incomplete Unicode escape"));
                            }
                            let hex: String = chars[i..end].iter().collect();
                            i = end;
                            char::from_u32(
                                u32::from_str_radix(&hex, 16)
                                    .map_err(|_| error("Invalid Unicode escape"))?,
                            )
                            .ok_or_else(|| error("Unsupported Unicode surrogate escape"))?
                        }
                        _ => return Err(error("Unsupported string escape")),
                    });
                } else {
                    value.push(ch);
                }
                if value.len() > MAX_STRING {
                    return Err(error("JavaScript string limit exceeded"));
                }
            }
            if !closed {
                return Err(error("Unterminated string"));
            }
            tokens.push(Token::String(value));
            continue;
        }
        let mut found = None;
        for op in ["===", "!==", "<=", ">=", "&&", "||", "==", "!="] {
            let op_chars: Vec<char> = op.chars().collect();
            if chars[i..].starts_with(&op_chars) {
                found = Some(op);
                break;
            }
        }
        if let Some(op) = found {
            i += op.len();
            tokens.push(Token::Symbol(op.into()));
        } else if "{}();,.+-*/%!=<>".contains(c) {
            i += 1;
            tokens.push(Token::Symbol(c.to_string()));
        } else {
            return Err(Error(format!("Unsupported JavaScript character: {c}")));
        }
    }
    tokens.push(Token::End);
    Ok(tokens)
}

#[derive(Clone, Debug)]
enum Expr {
    Literal(Value),
    Name(String),
    Unary(String, Box<Expr>),
    Binary(String, Box<Expr>, Box<Expr>),
    Assign(Box<Expr>, Box<Expr>),
    Member(Box<Expr>, String),
    Call(Box<Expr>, Vec<Expr>),
}
#[derive(Clone, Debug)]
enum Statement {
    Declare(String, bool, Expr),
    Function(String, Arc<Function>),
    Expression(Expr),
    Block(Vec<Statement>),
    If(Expr, Box<Statement>, Option<Box<Statement>>),
    While(Expr, Box<Statement>),
    Return(Option<Expr>),
    Empty,
}
#[derive(Clone, Debug)]
struct Function {
    params: Vec<String>,
    body: Vec<Statement>,
}
#[derive(Debug)]
pub struct Program(Vec<Statement>);
struct Parser {
    tokens: Vec<Token>,
    pos: usize,
    function_depth: usize,
}
impl Parser {
    fn at(&self, text: &str) -> bool {
        matches!(&self.tokens[self.pos], Token::Name(s) | Token::Symbol(s) if s == text)
    }
    fn eat(&mut self, text: &str) -> bool {
        if self.at(text) {
            self.pos += 1;
            true
        } else {
            false
        }
    }
    fn expect(&mut self, text: &str) -> Result<()> {
        if self.eat(text) {
            Ok(())
        } else {
            Err(Error(format!("Expected '{text}' at token {}", self.pos)))
        }
    }
    fn name(&mut self) -> Result<String> {
        if let Token::Name(s) = &self.tokens[self.pos] {
            if [
                "if", "else", "while", "function", "return", "let", "const", "var", "true",
                "false", "null",
            ]
            .contains(&s.as_str())
            {
                return Err(error("Reserved binding name"));
            }
            let name = s.clone();
            self.pos += 1;
            Ok(name)
        } else {
            Err(error("Expected identifier"))
        }
    }
    fn semicolon(&mut self) -> Result<()> {
        if self.eat(";") || self.at("}") || self.tokens[self.pos] == Token::End {
            Ok(())
        } else {
            Err(error("Semicolon required in this JavaScript subset"))
        }
    }
    fn block(&mut self, depth: usize) -> Result<Vec<Statement>> {
        self.expect("{")?;
        let mut body = vec![];
        while !self.at("}") {
            if self.tokens[self.pos] == Token::End {
                return Err(error("Unterminated block"));
            }
            body.push(self.statement(depth + 1)?);
        }
        self.expect("}")?;
        Ok(body)
    }
    fn statement(&mut self, depth: usize) -> Result<Statement> {
        if depth > MAX_DEPTH {
            return Err(error("JavaScript parser depth limit exceeded"));
        }
        if self.eat(";") {
            return Ok(Statement::Empty);
        }
        if self.at("{") {
            return Ok(Statement::Block(self.block(depth)?));
        }
        if self.at("var") {
            return Err(error("var semantics are not implemented; use let or const"));
        }
        if self.at("let") || self.at("const") {
            let constant = self.eat("const");
            if !constant {
                self.pos += 1;
            }
            let name = self.name()?;
            let expr = if self.eat("=") {
                self.expression(0, depth + 1)?
            } else {
                if constant {
                    return Err(error("const requires an initializer"));
                }
                Expr::Literal(Value::Undefined)
            };
            self.semicolon()?;
            return Ok(Statement::Declare(name, constant, expr));
        }
        if self.eat("function") {
            let name = self.name()?;
            self.expect("(")?;
            let mut params = vec![];
            if !self.at(")") {
                loop {
                    let param = self.name()?;
                    if params.contains(&param) {
                        return Err(error("Duplicate parameter"));
                    }
                    params.push(param);
                    if params.len() > 32 {
                        return Err(error("Parameter limit exceeded"));
                    }
                    if !self.eat(",") {
                        break;
                    }
                }
            }
            self.expect(")")?;
            self.function_depth += 1;
            let body = self.block(depth + 1)?;
            self.function_depth -= 1;
            return Ok(Statement::Function(
                name,
                Arc::new(Function { params, body }),
            ));
        }
        if self.eat("if") {
            self.expect("(")?;
            let condition = self.expression(0, depth + 1)?;
            self.expect(")")?;
            let yes = Box::new(self.statement(depth + 1)?);
            let no = if self.eat("else") {
                Some(Box::new(self.statement(depth + 1)?))
            } else {
                None
            };
            return Ok(Statement::If(condition, yes, no));
        }
        if self.eat("while") {
            self.expect("(")?;
            let condition = self.expression(0, depth + 1)?;
            self.expect(")")?;
            return Ok(Statement::While(
                condition,
                Box::new(self.statement(depth + 1)?),
            ));
        }
        if self.eat("return") {
            if self.function_depth == 0 {
                return Err(error("return outside function"));
            }
            let expr = if self.at(";") || self.at("}") {
                None
            } else {
                Some(self.expression(0, depth + 1)?)
            };
            self.semicolon()?;
            return Ok(Statement::Return(expr));
        }
        let expr = self.expression(0, depth + 1)?;
        self.semicolon()?;
        Ok(Statement::Expression(expr))
    }
    fn expression(&mut self, minimum: u8, depth: usize) -> Result<Expr> {
        if depth > MAX_DEPTH {
            return Err(error("JavaScript parser depth limit exceeded"));
        }
        let mut left = if self.at("!") || self.at("-") || self.at("+") {
            let Token::Symbol(op) = self.tokens[self.pos].clone() else {
                unreachable!()
            };
            self.pos += 1;
            Expr::Unary(op, Box::new(self.expression(8, depth + 1)?))
        } else if self.eat("(") {
            let expr = self.expression(0, depth + 1)?;
            self.expect(")")?;
            expr
        } else {
            let token = self.tokens[self.pos].clone();
            match token {
                Token::Number(n) => {
                    self.pos += 1;
                    Expr::Literal(Value::Number(n))
                }
                Token::String(s) => {
                    self.pos += 1;
                    Expr::Literal(Value::String(s))
                }
                Token::Name(name) => {
                    self.pos += 1;
                    match name.as_str() {
                        "true" => Expr::Literal(Value::Bool(true)),
                        "false" => Expr::Literal(Value::Bool(false)),
                        "null" => Expr::Literal(Value::Null),
                        _ => Expr::Name(name),
                    }
                }
                _ => return Err(error("Expected expression")),
            }
        };
        let mut chain = 0;
        loop {
            chain += 1;
            if chain > MAX_DEPTH {
                return Err(error("JavaScript expression chain limit exceeded"));
            }
            if self.at(".") && minimum <= 9 {
                self.pos += 1;
                let name = self.name()?;
                left = Expr::Member(Box::new(left), name);
                continue;
            }
            if self.at("(") && minimum <= 9 {
                self.pos += 1;
                let mut args = vec![];
                if !self.at(")") {
                    loop {
                        args.push(self.expression(0, depth + 1)?);
                        if args.len() > 32 {
                            return Err(error("Argument limit exceeded"));
                        }
                        if !self.eat(",") {
                            break;
                        }
                    }
                }
                self.expect(")")?;
                left = Expr::Call(Box::new(left), args);
                continue;
            }
            let Token::Symbol(op) = &self.tokens[self.pos] else {
                break;
            };
            let priority = match op.as_str() {
                "=" => 1,
                "||" => 2,
                "&&" => 3,
                "===" | "!==" | "==" | "!=" => 4,
                "<" | ">" | "<=" | ">=" => 5,
                "+" | "-" => 6,
                "*" | "/" | "%" => 7,
                _ => break,
            };
            if priority < minimum {
                break;
            }
            let op = op.clone();
            self.pos += 1;
            let right =
                self.expression(if op == "=" { priority } else { priority + 1 }, depth + 1)?;
            if op == "=" {
                if !matches!(left, Expr::Name(_) | Expr::Member(_, _)) {
                    return Err(error("Invalid assignment target"));
                }
                left = Expr::Assign(Box::new(left), Box::new(right));
            } else {
                left = Expr::Binary(op, Box::new(left), Box::new(right));
            }
        }
        Ok(left)
    }
}
pub fn parse(source: &str) -> Result<Program> {
    let mut parser = Parser {
        tokens: tokenize(source)?,
        pos: 0,
        function_depth: 0,
    };
    let mut statements = vec![];
    while parser.tokens[parser.pos] != Token::End {
        statements.push(parser.statement(0)?);
    }
    Ok(Program(statements))
}

#[derive(Clone, Debug)]
pub enum Value {
    Undefined,
    Null,
    Bool(bool),
    Number(f64),
    String(String),
    Node(NodeId),
    Document,
    Console,
    Math,
    Builtin(String, Option<NodeId>),
    Function(usize),
}
impl Value {
    pub fn text(&self) -> String {
        match self {
            Self::Undefined => "undefined".into(),
            Self::Null => "null".into(),
            Self::Bool(b) => b.to_string(),
            Self::Number(n) => n.to_string(),
            Self::String(s) => s.clone(),
            Self::Node(_) => "[object Element]".into(),
            Self::Document => "[object Document]".into(),
            Self::Console | Self::Math => "[object Object]".into(),
            Self::Builtin(_, _) | Self::Function(_) => "[function]".into(),
        }
    }
    fn truthy(&self) -> bool {
        match self {
            Self::Undefined | Self::Null => false,
            Self::Bool(b) => *b,
            Self::Number(n) => *n != 0.0 && !n.is_nan(),
            Self::String(s) => !s.is_empty(),
            _ => true,
        }
    }
    fn number(&self) -> f64 {
        match self {
            Self::Number(n) => *n,
            Self::Bool(b) => {
                if *b {
                    1.0
                } else {
                    0.0
                }
            }
            Self::Null => 0.0,
            Self::String(s) => {
                if s.trim().is_empty() {
                    0.0
                } else {
                    s.trim().parse().unwrap_or(f64::NAN)
                }
            }
            _ => f64::NAN,
        }
    }
}
fn equal(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Undefined, Value::Undefined) | (Value::Null, Value::Null) => true,
        (Value::Number(a), Value::Number(b)) => a == b,
        (Value::Bool(a), Value::Bool(b)) => a == b,
        (Value::String(a), Value::String(b)) => a == b,
        (Value::Node(a), Value::Node(b)) => a == b,
        (Value::Function(a), Value::Function(b)) => a == b,
        _ => false,
    }
}
struct Binding {
    value: Value,
    constant: bool,
}
struct Scope {
    parent: Option<usize>,
    bindings: HashMap<String, Binding>,
}
struct Closure {
    function: Arc<Function>,
    scope: usize,
}
enum Flow {
    Continue,
    Return(Value),
}

#[derive(Clone, Copy, Debug)]
pub struct Limits {
    pub steps: usize,
    pub scopes: usize,
    pub nodes: usize,
}
impl Default for Limits {
    fn default() -> Self {
        Self {
            steps: 50_000,
            scopes: 2048,
            nodes: 100_000,
        }
    }
}
pub struct Runtime {
    scopes: Vec<Scope>,
    functions: Vec<Closure>,
    listeners: HashMap<NodeId, Vec<usize>>,
    listener_count: usize,
    remaining: usize,
    text_remaining: usize,
    limits: Limits,
    pub console: Vec<String>,
}
impl Default for Runtime {
    fn default() -> Self {
        Self::new(Limits::default())
    }
}
impl Runtime {
    pub fn new(limits: Limits) -> Self {
        let mut bindings = HashMap::new();
        for (name, value) in [
            ("document", Value::Document),
            ("console", Value::Console),
            ("Math", Value::Math),
            ("undefined", Value::Undefined),
            ("NaN", Value::Number(f64::NAN)),
            ("Infinity", Value::Number(f64::INFINITY)),
            ("String", Value::Builtin("String".into(), None)),
            ("Number", Value::Builtin("Number".into(), None)),
        ] {
            bindings.insert(
                name.into(),
                Binding {
                    value,
                    constant: true,
                },
            );
        }
        Self {
            scopes: vec![Scope {
                parent: None,
                bindings,
            }],
            functions: vec![],
            listeners: HashMap::new(),
            listener_count: 0,
            remaining: limits.steps,
            text_remaining: 1024 * 1024,
            limits,
            console: vec![],
        }
    }
    fn charge_text(&mut self, size: usize) -> Result<()> {
        if size > self.text_remaining {
            return Err(error("JavaScript retained-text budget exhausted"));
        }
        self.text_remaining -= size;
        Ok(())
    }
    pub fn dispatch_click(&mut self, target: NodeId, document: &mut Document) -> Result<bool> {
        if target >= document.nodes.len() {
            return Err(error("Invalid click target"));
        }
        let mut path = vec![];
        let mut ancestor = Some(target);
        while let Some(id) = ancestor {
            if path.len() >= 256 {
                return Err(error("Event path depth exceeded"));
            }
            path.push(id);
            ancestor = document.nodes[id].parent;
        }
        if path.last() != Some(&0) {
            return Ok(false);
        }
        let mut handled = false;
        for id in path {
            self.tick(0)?;
            if let Some(source) = document.attr(id, "onclick").map(str::to_owned) {
                if source.len() > 16 * 1024 {
                    return Err(error("Click handler source limit exceeded"));
                }
                let program = parse(&source)?;
                self.execute(&program, document)?;
                handled = true;
            }
            let listeners = self.listeners.get(&id).cloned().unwrap_or_default();
            for function in listeners {
                self.eval(
                    &Expr::Call(Box::new(Expr::Literal(Value::Function(function))), vec![]),
                    0,
                    document,
                    0,
                )?;
                handled = true;
            }
        }
        Ok(handled)
    }
    fn retain(&mut self, value: &Value) -> Result<()> {
        if let Value::String(text) = value {
            self.charge_text(text.len())?;
        }
        Ok(())
    }
    fn tick(&mut self, depth: usize) -> Result<()> {
        if depth > MAX_DEPTH {
            return Err(error("JavaScript execution depth limit exceeded"));
        }
        if self.remaining == 0 {
            return Err(error("JavaScript instruction budget exhausted"));
        }
        self.remaining -= 1;
        Ok(())
    }
    fn scope(&mut self, parent: usize) -> Result<usize> {
        if self.scopes.len() >= self.limits.scopes {
            return Err(error("JavaScript scope budget exhausted"));
        }
        let id = self.scopes.len();
        self.scopes.push(Scope {
            parent: Some(parent),
            bindings: HashMap::new(),
        });
        Ok(id)
    }
    fn find(&self, mut scope: usize, name: &str) -> Option<usize> {
        loop {
            if self.scopes[scope].bindings.contains_key(name) {
                return Some(scope);
            }
            scope = self.scopes[scope].parent?;
        }
    }
    pub fn global(&self, name: &str) -> Option<Value> {
        self.scopes[0].bindings.get(name).map(|b| b.value.clone())
    }
    pub fn execute(&mut self, program: &Program, document: &mut Document) -> Result<()> {
        self.sequence(&program.0, 0, document, 0)?;
        Ok(())
    }
    fn sequence(
        &mut self,
        statements: &[Statement],
        scope: usize,
        doc: &mut Document,
        depth: usize,
    ) -> Result<Flow> {
        for statement in statements {
            let flow = self.statement(statement, scope, doc, depth + 1)?;
            if matches!(flow, Flow::Return(_)) {
                return Ok(flow);
            }
        }
        Ok(Flow::Continue)
    }
    fn statement(
        &mut self,
        statement: &Statement,
        scope: usize,
        doc: &mut Document,
        depth: usize,
    ) -> Result<Flow> {
        self.tick(depth)?;
        match statement {
            Statement::Declare(name, constant, expr) => {
                if self.scopes[scope].bindings.contains_key(name) {
                    return Err(error("Duplicate declaration"));
                }
                let value = self.eval(expr, scope, doc, depth + 1)?;
                self.retain(&value)?;
                self.scopes[scope].bindings.insert(
                    name.clone(),
                    Binding {
                        value,
                        constant: *constant,
                    },
                );
            }
            Statement::Function(name, function) => {
                if self.scopes[scope].bindings.contains_key(name) {
                    return Err(error("Duplicate declaration"));
                }
                let id = self.functions.len();
                self.functions.push(Closure {
                    function: function.clone(),
                    scope,
                });
                self.scopes[scope].bindings.insert(
                    name.clone(),
                    Binding {
                        value: Value::Function(id),
                        constant: false,
                    },
                );
            }
            Statement::Expression(expr) => {
                self.eval(expr, scope, doc, depth + 1)?;
            }
            Statement::Block(body) => {
                let block = self.scope(scope)?;
                return self.sequence(body, block, doc, depth + 1);
            }
            Statement::If(expr, yes, no) => {
                if self.eval(expr, scope, doc, depth + 1)?.truthy() {
                    return self.statement(yes, scope, doc, depth + 1);
                } else if let Some(no) = no {
                    return self.statement(no, scope, doc, depth + 1);
                }
            }
            Statement::While(expr, body) => {
                while self.eval(expr, scope, doc, depth + 1)?.truthy() {
                    let flow = self.statement(body, scope, doc, depth + 1)?;
                    if matches!(flow, Flow::Return(_)) {
                        return Ok(flow);
                    }
                }
            }
            Statement::Return(expr) => {
                return Ok(Flow::Return(if let Some(e) = expr {
                    self.eval(e, scope, doc, depth + 1)?
                } else {
                    Value::Undefined
                }))
            }
            Statement::Empty => {}
        }
        Ok(Flow::Continue)
    }
    fn eval(
        &mut self,
        expr: &Expr,
        scope: usize,
        doc: &mut Document,
        depth: usize,
    ) -> Result<Value> {
        self.tick(depth)?;
        match expr {
            Expr::Literal(value) => Ok(value.clone()),
            Expr::Name(name) => self
                .find(scope, name)
                .map(|s| self.scopes[s].bindings[name].value.clone())
                .ok_or_else(|| Error(format!("Unknown binding: {name}"))),
            Expr::Unary(op, expr) => {
                let value = self.eval(expr, scope, doc, depth + 1)?;
                Ok(match op.as_str() {
                    "!" => Value::Bool(!value.truthy()),
                    "-" => Value::Number(-value.number()),
                    _ => Value::Number(value.number()),
                })
            }
            Expr::Binary(op, left, right) => {
                let left = self.eval(left, scope, doc, depth + 1)?;
                if op == "&&" && !left.truthy() || op == "||" && left.truthy() {
                    return Ok(left);
                }
                let right = self.eval(right, scope, doc, depth + 1)?;
                let (a, b) = (left.number(), right.number());
                Ok(match op.as_str() {
                    "+" if matches!(left, Value::String(_))
                        || matches!(right, Value::String(_)) =>
                    {
                        let a = left.text();
                        let b = right.text();
                        if a.len() + b.len() > MAX_STRING {
                            return Err(error("JavaScript string limit exceeded"));
                        }
                        Value::String(a + &b)
                    }
                    "+" => Value::Number(a + b),
                    "-" => Value::Number(a - b),
                    "*" => Value::Number(a * b),
                    "/" => Value::Number(a / b),
                    "%" => Value::Number(a % b),
                    "===" => Value::Bool(equal(&left, &right)),
                    "!==" => Value::Bool(!equal(&left, &right)),
                    "==" | "!=" => {
                        return Err(error("Loose equality is not implemented; use === or !=="))
                    }
                    "<" | ">" | "<=" | ">=" => {
                        let result = if let (Value::String(a), Value::String(b)) = (&left, &right) {
                            match op.as_str() {
                                "<" => a < b,
                                ">" => a > b,
                                "<=" => a <= b,
                                _ => a >= b,
                            }
                        } else {
                            match op.as_str() {
                                "<" => a < b,
                                ">" => a > b,
                                "<=" => a <= b,
                                _ => a >= b,
                            }
                        };
                        Value::Bool(result)
                    }
                    "&&" | "||" => right,
                    _ => return Err(error("Unsupported operator")),
                })
            }
            Expr::Assign(target, expr) => {
                let value = self.eval(expr, scope, doc, depth + 1)?;
                match target.as_ref() {
                    Expr::Name(name) => {
                        let s = self
                            .find(scope, name)
                            .ok_or_else(|| error("Assignment to undeclared variable"))?;
                        if self.scopes[s].bindings[name].constant {
                            return Err(error("Assignment to constant"));
                        }
                        self.retain(&value)?;
                        let binding = self.scopes[s].bindings.get_mut(name).unwrap();
                        binding.value = value.clone();
                    }
                    Expr::Member(object, name) => {
                        let object = self.eval(object, scope, doc, depth + 1)?;
                        self.set_member(object, name, &value, doc)?;
                    }
                    _ => return Err(error("Invalid assignment target")),
                }
                Ok(value)
            }
            Expr::Member(object, name) => {
                let object = self.eval(object, scope, doc, depth + 1)?;
                self.member(object, name, doc)
            }
            Expr::Call(callee, args) => {
                let callee = self.eval(callee, scope, doc, depth + 1)?;
                let args = args
                    .iter()
                    .map(|a| self.eval(a, scope, doc, depth + 1))
                    .collect::<Result<Vec<_>>>()?;
                match callee {
                    Value::Function(id) => {
                        let closure = &self.functions[id];
                        let function = closure.function.clone();
                        let parent = closure.scope;
                        let local = self.scope(parent)?;
                        for (i, param) in function.params.iter().enumerate() {
                            let value = args.get(i).cloned().unwrap_or(Value::Undefined);
                            self.retain(&value)?;
                            self.scopes[local].bindings.insert(
                                param.clone(),
                                Binding {
                                    value,
                                    constant: false,
                                },
                            );
                        }
                        match self.sequence(&function.body, local, doc, depth + 1)? {
                            Flow::Return(v) => Ok(v),
                            Flow::Continue => Ok(Value::Undefined),
                        }
                    }
                    Value::Builtin(name, node) => self.builtin(&name, node, &args, doc),
                    _ => Err(error("Value is not callable")),
                }
            }
        }
    }
    fn member(&self, value: Value, name: &str, doc: &Document) -> Result<Value> {
        let builtin = |name: &str, node| Ok(Value::Builtin(name.into(), node));
        match value {
            Value::Document => match name {
                "getElementById" | "querySelector" | "createElement" => builtin(name, None),
                "body" => Ok(doc
                    .elements("body")
                    .first()
                    .map(|&id| Value::Node(id))
                    .unwrap_or(Value::Null)),
                "title" => Ok(Value::String(
                    doc.elements("title")
                        .first()
                        .map(|&id| doc.text_content(id))
                        .unwrap_or_default(),
                )),
                _ => Err(error("Unsupported document property")),
            },
            Value::Node(id) => match name {
                "textContent" => Ok(Value::String(doc.text_content(id))),
                "id" | "className" => Ok(Value::String(
                    doc.attr(id, if name == "className" { "class" } else { name })
                        .unwrap_or("")
                        .into(),
                )),
                "tagName" => Ok(Value::String(
                    doc.tag(id).unwrap_or("").to_ascii_uppercase(),
                )),
                "setAttribute" | "getAttribute" | "appendChild" | "addEventListener" => {
                    builtin(name, Some(id))
                }
                _ => Err(error("Unsupported element property")),
            },
            Value::Console if name == "log" => builtin("console.log", None),
            Value::Math if ["abs", "floor", "ceil", "round", "min", "max"].contains(&name) => {
                builtin(&format!("Math.{name}"), None)
            }
            Value::String(s) if name == "length" => {
                Ok(Value::Number(s.encode_utf16().count() as f64))
            }
            Value::Null | Value::Undefined => {
                Err(error("Cannot read property of null or undefined"))
            }
            _ => Err(error("Unsupported property")),
        }
    }
    fn bounded_text(&self, value: &Value) -> Result<String> {
        let text = value.text();
        if text.len() > MAX_STRING {
            Err(error("JavaScript string limit exceeded"))
        } else {
            Ok(text)
        }
    }
    fn set_member(
        &mut self,
        object: Value,
        name: &str,
        value: &Value,
        doc: &mut Document,
    ) -> Result<()> {
        let text = self.bounded_text(value)?;
        self.charge_text(text.len())?;
        match object {
            Value::Node(id) if name == "textContent" => self.set_text(doc, id, text),
            Value::Node(id) if name == "id" || name == "className" => {
                doc.set_attribute(id, if name == "className" { "class" } else { "id" }, &text);
                Ok(())
            }
            Value::Document if name == "title" => {
                let id = if let Some(&id) = doc.elements("title").first() {
                    id
                } else {
                    self.node_budget(doc)?;
                    let parent = doc.elements("head").first().copied().unwrap_or(0);
                    doc.append(
                        parent,
                        NodeKind::Element {
                            tag: "title".into(),
                            attrs: Default::default(),
                        },
                    )
                };
                self.set_text(doc, id, text)
            }
            _ => Err(error("Unsupported property assignment")),
        }
    }
    fn node_budget(&self, doc: &Document) -> Result<()> {
        if doc.nodes.len() >= self.limits.nodes {
            Err(error("DOM node budget exhausted"))
        } else {
            Ok(())
        }
    }
    fn set_text(&self, doc: &mut Document, id: NodeId, text: String) -> Result<()> {
        if matches!(doc.nodes[id].kind, NodeKind::Text(_)) {
            doc.nodes[id].kind = NodeKind::Text(text);
            return Ok(());
        }
        if !text.is_empty() {
            self.node_budget(doc)?;
        }
        for child in std::mem::take(&mut doc.nodes[id].children) {
            doc.nodes[child].parent = None;
        }
        if !text.is_empty() {
            doc.append(id, NodeKind::Text(text));
        }
        Ok(())
    }
    fn builtin(
        &mut self,
        name: &str,
        node: Option<NodeId>,
        args: &[Value],
        doc: &mut Document,
    ) -> Result<Value> {
        let arg = |i| args.get(i).cloned().unwrap_or(Value::Undefined);
        match name {
            "String" => Ok(Value::String(if args.is_empty() {
                String::new()
            } else {
                self.bounded_text(&arg(0))?
            })),
            "Number" => Ok(Value::Number(if args.is_empty() {
                0.0
            } else {
                arg(0).number()
            })),
            "console.log" => {
                let text = args.iter().map(Value::text).collect::<Vec<_>>().join(" ");
                if text.len() > MAX_STRING {
                    return Err(error("Console string limit exceeded"));
                }
                if self.console.len() < 32 {
                    self.charge_text(text.len())?;
                    self.console.push(text);
                }
                Ok(Value::Undefined)
            }
            "getElementById" | "querySelector" => {
                let query = self.bounded_text(&arg(0))?;
                let simple = query.strip_prefix(['#', '.']).unwrap_or(&query);
                if name == "querySelector"
                    && (simple.is_empty()
                        || !simple
                            .chars()
                            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_'))
                {
                    return Err(error(
                        "Only simple tag, #id or .class query selectors are supported",
                    ));
                }
                if name == "querySelector"
                    && (query.is_empty()
                        || query
                            .chars()
                            .any(|c| c.is_whitespace() || "[]:>+~,*.".contains(c))
                            && !query.starts_with('.'))
                {
                    return Err(error(
                        "Only simple tag, #id or .class query selectors are supported",
                    ));
                }
                let mut stack = vec![0];
                while let Some(id) = stack.pop() {
                    self.tick(0)?;
                    let hit = if name == "getElementById" {
                        doc.attr(id, "id") == Some(query.as_str())
                    } else if let Some(q) = query.strip_prefix('#') {
                        doc.attr(id, "id") == Some(q)
                    } else if let Some(q) = query.strip_prefix('.') {
                        doc.attr(id, "class")
                            .is_some_and(|s| s.split_whitespace().any(|c| c == q))
                    } else {
                        doc.tag(id)
                            .is_some_and(|tag| tag.eq_ignore_ascii_case(&query))
                    };
                    if hit {
                        return Ok(Value::Node(id));
                    }
                    stack.extend(doc.nodes[id].children.iter().rev());
                }
                Ok(Value::Null)
            }
            "createElement" => {
                self.node_budget(doc)?;
                let tag = self.bounded_text(&arg(0))?.to_ascii_lowercase();
                if tag.is_empty()
                    || !tag.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
                    || !tag.as_bytes()[0].is_ascii_alphabetic()
                {
                    return Err(error("Invalid element name"));
                }
                let id = doc.nodes.len();
                doc.nodes.push(bridge_dom::Node {
                    kind: NodeKind::Element {
                        tag,
                        attrs: Default::default(),
                    },
                    parent: None,
                    children: vec![],
                });
                Ok(Value::Node(id))
            }
            "setAttribute" => {
                let id = node.ok_or_else(|| error("Missing element receiver"))?;
                let key = self.bounded_text(&arg(0))?;
                let value = self.bounded_text(&arg(1))?;
                self.charge_text(key.len() + value.len())?;
                if key.is_empty()
                    || key
                        .chars()
                        .any(|c| c.is_whitespace() || "<>/=\"'".contains(c))
                {
                    return Err(error("Invalid attribute name"));
                }
                doc.set_attribute(id, &key, &value);
                Ok(Value::Undefined)
            }
            "getAttribute" => Ok(doc
                .attr(
                    node.ok_or_else(|| error("Missing element receiver"))?,
                    &arg(0).text().to_ascii_lowercase(),
                )
                .map(|v| Value::String(v.into()))
                .unwrap_or(Value::Null)),
            "addEventListener" => {
                let node = node.ok_or_else(|| error("Missing element receiver"))?;
                if arg(0).text() != "click" {
                    return Err(error("Only click event listeners are implemented"));
                }
                let Value::Function(function) = arg(1) else {
                    return Err(error("Listener must be a Bridge function"));
                };
                if self
                    .listeners
                    .get(&node)
                    .is_some_and(|v| v.contains(&function))
                {
                    return Ok(Value::Undefined);
                }
                if self.listener_count >= 64 {
                    return Err(error("Event listener budget exhausted"));
                }
                self.listeners.entry(node).or_default().push(function);
                self.listener_count += 1;
                Ok(Value::Undefined)
            }
            "appendChild" => {
                let parent = node.ok_or_else(|| error("Missing element receiver"))?;
                let Value::Node(child) = arg(0) else {
                    return Err(error("appendChild requires an element"));
                };
                let mut ancestor = Some(parent);
                let mut depth = 0;
                while let Some(id) = ancestor {
                    depth += 1;
                    if depth >= 128 {
                        return Err(error("DOM depth budget exhausted"));
                    }
                    ancestor = doc.nodes[id].parent;
                }
                doc.reparent(child, parent).map_err(|e| Error(e.into()))?;
                Ok(Value::Node(child))
            }
            "Math.abs" => Ok(Value::Number(arg(0).number().abs())),
            "Math.floor" => Ok(Value::Number(arg(0).number().floor())),
            "Math.ceil" => Ok(Value::Number(arg(0).number().ceil())),
            "Math.round" => Ok(Value::Number((arg(0).number() + 0.5).floor())),
            "Math.min" | "Math.max" => {
                let mut n = if name == "Math.min" {
                    f64::INFINITY
                } else {
                    f64::NEG_INFINITY
                };
                for value in args {
                    let v = value.number();
                    if v.is_nan() {
                        return Ok(Value::Number(f64::NAN));
                    }
                    n = if name == "Math.min" {
                        n.min(v)
                    } else {
                        n.max(v)
                    };
                }
                Ok(Value::Number(n))
            }
            _ => Err(error("Unsupported builtin")),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn run(source: &str) -> Runtime {
        let mut runtime = Runtime::default();
        runtime
            .execute(&parse(source).unwrap(), &mut Document::default())
            .unwrap();
        runtime
    }
    #[test]
    fn retained_text_and_scope_budgets() {
        let source = format!(
            "let s='{}'; while(true){{const copy=s;}}",
            "x".repeat(40_000)
        );
        let e = Runtime::default()
            .execute(&parse(&source).unwrap(), &mut Document::default())
            .unwrap_err();
        assert!(e.0.contains("retained-text"));
        let mut r = Runtime::new(Limits {
            scopes: 4,
            ..Limits::default()
        });
        assert!(r
            .execute(&parse("while(true){}").unwrap(), &mut Document::default())
            .unwrap_err()
            .0
            .contains("scope budget"));
    }
    #[test]
    fn queries_validate_selector_subset() {
        let mut d = Document::default();
        for query in [".a.b", "#a b", "div:hover", "[id]", ""] {
            let source = format!("document.querySelector('{query}');");
            assert!(Runtime::default()
                .execute(&parse(&source).unwrap(), &mut d)
                .is_err());
        }
        assert!(parse("var x=1;").is_err());
    }
    #[test]
    fn click_callbacks_preserve_lexical_state_and_bubble() {
        let mut d = Document::default();
        let parent = d.append(
            0,
            NodeKind::Element {
                tag: "div".into(),
                attrs: Default::default(),
            },
        );
        let button = d.append(
            parent,
            NodeKind::Element {
                tag: "button".into(),
                attrs: Default::default(),
            },
        );
        d.set_attribute(button, "id", "go");
        d.set_attribute(parent, "onclick", "count=count+10;");
        let mut r = Runtime::default();
        r.execute(&parse("let count=0;function increment(){count=count+1;}document.getElementById('go').addEventListener('click',increment);").unwrap(),&mut d).unwrap();
        assert!(r.dispatch_click(button, &mut d).unwrap());
        assert_eq!(r.global("count").unwrap().text(), "11");
        r.dispatch_click(button, &mut d).unwrap();
        assert_eq!(r.global("count").unwrap().text(), "22");
    }
    #[test]
    fn click_limits_and_detached_targets() {
        let mut d = Document::default();
        let id = d.append(
            0,
            NodeKind::Element {
                tag: "p".into(),
                attrs: Default::default(),
            },
        );
        d.set_attribute(id, "onclick", "while(true){}");
        let mut r = Runtime::new(Limits {
            steps: 100,
            ..Limits::default()
        });
        assert!(r
            .dispatch_click(id, &mut d)
            .unwrap_err()
            .0
            .contains("budget"));
        assert!(r.dispatch_click(999, &mut d).is_err());
        d.nodes[id].parent = None;
        assert!(!Runtime::default().dispatch_click(id, &mut d).unwrap());
    }
    #[test]
    fn listener_types_duplicates_and_caps() {
        let mut d = Document::default();
        let id = d.append(
            0,
            NodeKind::Element {
                tag: "p".into(),
                attrs: Default::default(),
            },
        );
        d.set_attribute(id, "id", "p");
        let mut r = Runtime::default();
        r.execute(&parse("function f(){}const p=document.getElementById('p');p.addEventListener('click',f);p.addEventListener('click',f);").unwrap(),&mut d).unwrap();
        assert_eq!(r.listener_count, 1);
        for source in [
            "p.addEventListener('load',f);",
            "p.addEventListener('click',2);",
        ] {
            assert!(r.execute(&parse(source).unwrap(), &mut d).is_err());
        }
        r.listener_count = 64;
        assert!(r
            .execute(
                &parse("function g(){}p.addEventListener('click',g);").unwrap(),
                &mut d
            )
            .unwrap_err()
            .0
            .contains("listener budget"));
    }
    #[test]
    fn arithmetic_and_precedence() {
        assert_eq!(
            run("let n = (2 + 3) * 4 - 6 / 2;")
                .global("n")
                .unwrap()
                .text(),
            "17"
        );
    }
    #[test]
    fn lexer_strings_comments_unicode() {
        let r = run("/*skip*/ let s = '🌉' + '\\u0041'; //skip\nlet n=s.length;");
        assert_eq!(r.global("s").unwrap().text(), "🌉A");
        assert_eq!(r.global("n").unwrap().text(), "3");
    }
    #[test]
    fn functions_closures_and_return() {
        let r = run("function make(n) { function add(x) { return n + x; } return add; } let f=make(4); let n=f(7);");
        assert_eq!(r.global("n").unwrap().text(), "11");
    }
    #[test]
    fn branches_loop_and_scope() {
        let r = run("let n=0; while(n<5){n=n+1;} if(n===5){let hidden=7;n=n*2;} else {n=0;}");
        assert_eq!(r.global("n").unwrap().text(), "10");
        assert!(r.global("hidden").is_none());
    }
    #[test]
    fn short_circuit_and_math() {
        let r = run("let n=false && missing(); let m=true || missing(); let x=Math.max(2,7,3);");
        assert_eq!(r.global("x").unwrap().text(), "7");
    }
    #[test]
    fn const_and_unknown_binding_errors() {
        for s in ["const n=2;n=3;", "missing();", "x=2;"] {
            assert!(Runtime::default()
                .execute(&parse(s).unwrap(), &mut Document::default())
                .is_err());
        }
    }
    #[test]
    fn malformed_and_unsupported_syntax() {
        for s in [
            "let x='oops",
            "/*no end",
            "return 1;",
            "let x=;",
            "let x=1 let y=2;",
            "const x;",
            "let x=[];",
        ] {
            assert!(parse(s).is_err(), "{s}");
        }
    }
    #[test]
    fn infinite_loop_is_bounded() {
        let mut r = Runtime::new(Limits {
            steps: 100,
            ..Limits::default()
        });
        let e = r
            .execute(&parse("while(true){} ").unwrap(), &mut Document::default())
            .unwrap_err();
        assert!(e.0.contains("budget"));
    }
    #[test]
    fn recursion_and_parser_depth_are_bounded() {
        let e = Runtime::default()
            .execute(
                &parse("function f(){return f();} f();").unwrap(),
                &mut Document::default(),
            )
            .unwrap_err();
        assert!(e.0.contains("depth"));
        assert!(parse(&format!("let x={}1{};", "(".repeat(200), ")".repeat(200))).is_err());
    }
    #[test]
    fn scripts_share_globals_and_budget() {
        let mut r = Runtime::new(Limits {
            steps: 50,
            ..Limits::default()
        });
        let mut d = Document::default();
        r.execute(&parse("let n=2;").unwrap(), &mut d).unwrap();
        r.execute(&parse("n=n+3;").unwrap(), &mut d).unwrap();
        assert_eq!(r.global("n").unwrap().text(), "5");
        assert!(r.execute(&parse("while(true){}").unwrap(), &mut d).is_err());
    }
    #[test]
    fn dom_mutation_creation_and_cycles() {
        let mut d = Document::default();
        let body = d.append(
            0,
            NodeKind::Element {
                tag: "body".into(),
                attrs: HashMap::<String, String>::new().into_iter().collect(),
            },
        );
        let mut r = Runtime::default();
        r.execute(&parse("let p=document.createElement('p');p.id='result';p.textContent='Own engine';document.body.appendChild(p);document.getElementById('result').setAttribute('class','ready');document.title='Bridge JS';").unwrap(),&mut d).unwrap();
        let p = d.nodes[body].children[0];
        assert_eq!(d.text_content(p), "Own engine");
        assert_eq!(d.attr(p, "class"), Some("ready"));
        assert!(r
            .execute(&parse("p.appendChild(document.body);").unwrap(), &mut d)
            .is_err());
    }
    #[test]
    fn detached_nodes_are_not_queried() {
        let mut d = Document::default();
        let mut r = Runtime::default();
        r.execute(&parse("let p=document.createElement('p');p.id='detached';let result=document.getElementById('detached');").unwrap(),&mut d).unwrap();
        assert!(matches!(r.global("result"), Some(Value::Null)));
    }
    #[test]
    fn string_and_node_limits() {
        assert!(tokenize(&"x".repeat(MAX_SOURCE + 1)).is_err());
        assert!(tokenize(&";".repeat(MAX_TOKENS + 1)).is_err());
        let mut d = Document::default();
        let mut r = Runtime::new(Limits {
            nodes: 1,
            ..Limits::default()
        });
        assert!(r
            .execute(&parse("document.createElement('p');").unwrap(), &mut d)
            .is_err());
        let source = format!("let s='{}';s=s+s;", "x".repeat(40_000));
        assert!(Runtime::default()
            .execute(&parse(&source).unwrap(), &mut Document::default())
            .is_err());
    }
}
