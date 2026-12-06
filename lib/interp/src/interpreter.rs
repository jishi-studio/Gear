use std::collections::HashMap;
use gear_ast::*;

#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Int(i64),
    Double(f64),
    Bool(bool),
    Str(String),
    Char(char),
    Void,
    Struct(HashMap<String, Value>),
    Tuple(Vec<Value>),
    Array(Vec<Value>),
    Dict(HashMap<String, Value>),
    Optional(Option<Box<Value>>),
    Enum {
        name: String,
        case: String,
        associated: Vec<Value>,
    },
}

pub struct InterpError {
    pub message: String,
}

impl std::fmt::Display for InterpError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "Runtime error: {}", self.message)
    }
}

enum Flow {
    Normal,
    Return(Value),
    Break,
    Continue,
}

pub struct Interpreter {
    functions: HashMap<String, FuncDecl>,
    structs: HashMap<String, StructDecl>,
    enums: HashMap<String, EnumDecl>,
    scopes: Vec<HashMap<String, Value>>,
}

pub fn interpret(program: &Program) -> Result<(), InterpError> {
    let mut interp = Interpreter::new();

    for item in &program.items {
        match item {
            Item::Func(f) => {
                interp.functions.insert(f.name.clone(), f.clone());
            }
            Item::Struct(s) => {
                interp.structs.insert(s.name.clone(), s.clone());
            }
            Item::Enum(e) => {
                interp.enums.insert(e.name.clone(), e.clone());
            }
            Item::Stmt(_) => {}
        }
    }

    let mut top_level: Vec<Stmt> = Vec::new();
    for item in &program.items {
        if let Item::Stmt(s) = item {
            top_level.push(s.clone());
        }
    }

    if !top_level.is_empty() {
        interp.scopes.push(HashMap::new());
        for stmt in &top_level {
            match interp.exec_stmt(stmt)? {
                Flow::Return(_) => break,
                _ => {}
            }
        }
        interp.scopes.pop();
    }

    Ok(())
}

impl Interpreter {
    fn new() -> Self {
        Interpreter {
            functions: HashMap::new(),
            structs: HashMap::new(),
            enums: HashMap::new(),
            scopes: Vec::new(),
        }
    }

    fn current_scope(&mut self) -> &mut HashMap<String, Value> {
        self.scopes.last_mut().expect("no scope")
    }

    fn lookup(&self, name: &str) -> Option<&Value> {
        for scope in self.scopes.iter().rev() {
            if let Some(v) = scope.get(name) {
                return Some(v);
            }
        }
        None
    }

    fn exec_stmt(&mut self, stmt: &Stmt) -> Result<Flow, InterpError> {
        match stmt {
            Stmt::Let { name, value, .. } | Stmt::Var { name, value, .. } => {
                let v = self.eval_expr(value)?;
                self.current_scope().insert(name.clone(), v);
                Ok(Flow::Normal)
            }

            Stmt::Assign { target, op, value, .. } => {
                let new_val = self.eval_expr(value)?;
                match target {
                    Expr::Ident { name, .. } => {
                        let current = self.lookup(name).cloned();
                        let updated = match (op, current) {
                            (AssignOp::Assign, _) => new_val,
                            (AssignOp::AddAssign, Some(Value::Int(n))) => {
                                if let Value::Int(m) = new_val {
                                    Value::Int(n + m)
                                } else {
                                    return Err(InterpError { message: "type mismatch in +=".to_string() });
                                }
                            }
                            (AssignOp::AddAssign, Some(Value::Double(n))) => {
                                match new_val {
                                    Value::Double(m) => Value::Double(n + m),
                                    Value::Int(m) => Value::Double(n + m as f64),
                                    _ => return Err(InterpError { message: "type mismatch in +=".to_string() }),
                                }
                            }
                            (AssignOp::AddAssign, Some(Value::Str(s))) => {
                                if let Value::Str(t) = new_val {
                                    Value::Str(s + &t)
                                } else {
                                    return Err(InterpError { message: "type mismatch in +=".to_string() });
                                }
                            }
                            (AssignOp::SubAssign, Some(Value::Int(n))) => {
                                if let Value::Int(m) = new_val {
                                    Value::Int(n - m)
                                } else {
                                    return Err(InterpError { message: "type mismatch in -=".to_string() });
                                }
                            }
                            (AssignOp::SubAssign, Some(Value::Double(n))) => {
                                match new_val {
                                    Value::Double(m) => Value::Double(n - m),
                                    Value::Int(m) => Value::Double(n - m as f64),
                                    _ => return Err(InterpError { message: "type mismatch in -=".to_string() }),
                                }
                            }
                            (AssignOp::MulAssign, Some(Value::Int(n))) => {
                                if let Value::Int(m) = new_val {
                                    Value::Int(n * m)
                                } else {
                                    return Err(InterpError { message: "type mismatch in *=".to_string() });
                                }
                            }
                            (AssignOp::MulAssign, Some(Value::Double(n))) => {
                                match new_val {
                                    Value::Double(m) => Value::Double(n * m),
                                    Value::Int(m) => Value::Double(n * m as f64),
                                    _ => return Err(InterpError { message: "type mismatch in *=".to_string() }),
                                }
                            }
                            (AssignOp::DivAssign, Some(Value::Int(n))) => {
                                if let Value::Int(m) = new_val {
                                    if m == 0 {
                                        return Err(InterpError { message: "division by zero".to_string() });
                                    }
                                    Value::Int(n / m)
                                } else {
                                    return Err(InterpError { message: "type mismatch in /=".to_string() });
                                }
                            }
                            (AssignOp::DivAssign, Some(Value::Double(n))) => {
                                match new_val {
                                    Value::Double(m) => {
                                        if m == 0.0 {
                                            return Err(InterpError { message: "division by zero".to_string() });
                                        }
                                        Value::Double(n / m)
                                    }
                                    Value::Int(m) => {
                                        if m == 0 {
                                            return Err(InterpError { message: "division by zero".to_string() });
                                        }
                                        Value::Double(n / m as f64)
                                    }
                                    _ => return Err(InterpError { message: "type mismatch in /=".to_string() }),
                                }
                            }
                            (AssignOp::ModAssign, Some(Value::Int(n))) => {
                                if let Value::Int(m) = new_val {
                                    if m == 0 {
                                        return Err(InterpError { message: "modulo by zero".to_string() });
                                    }
                                    Value::Int(n % m)
                                } else {
                                    return Err(InterpError { message: "type mismatch in %=".to_string() });
                                }
                            }
                            (_, None) => {
                                return Err(InterpError {
                                    message: format!("undefined variable '{}'", name),
                                })
                            }
                            _ => {
                                return Err(InterpError { message: "type mismatch in assignment".to_string() })
                            }
                        };
                        for scope in self.scopes.iter_mut().rev() {
                            if scope.contains_key(name) {
                                scope.insert(name.clone(), updated);
                                return Ok(Flow::Normal);
                            }
                        }
                        Err(InterpError {
                            message: format!("undefined variable '{}'", name),
                        })
                    }
                    _ => Err(InterpError { message: "invalid assignment target".to_string() }),
                }
            }

            Stmt::Return { value, .. } => {
                let v = self.eval_expr(value)?;
                Ok(Flow::Return(v))
            }

            Stmt::If { cond, then_block, else_block, .. } => {
                let c = self.eval_expr(cond)?;
                match c {
                    Value::Bool(true) => self.exec_block(then_block),
                    Value::Bool(false) => {
                        if let Some(eb) = else_block {
                            self.exec_block(eb)
                        } else {
                            Ok(Flow::Normal)
                        }
                    }
                    _ => Err(InterpError { message: "if condition must be Bool".to_string() }),
                }
            }

            Stmt::While { cond, body, .. } => {
                loop {
                    let c = self.eval_expr(cond)?;
                    match c {
                        Value::Bool(true) => {
                            match self.exec_block(body)? {
                                Flow::Break => break,
                                Flow::Continue => continue,
                                Flow::Return(v) => return Ok(Flow::Return(v)),
                                Flow::Normal => {}
                            }
                        }
                        Value::Bool(false) => break,
                        _ => return Err(InterpError { message: "while condition must be Bool".to_string() }),
                    }
                }
                Ok(Flow::Normal)
            }

            Stmt::RepeatWhile { body, cond, .. } => {
                loop {
                    match self.exec_block(body)? {
                        Flow::Break => break,
                        Flow::Continue => {}
                        Flow::Return(v) => return Ok(Flow::Return(v)),
                        Flow::Normal => {}
                    }
                    let c = self.eval_expr(cond)?;
                    match c {
                        Value::Bool(true) => continue,
                        Value::Bool(false) => break,
                        _ => return Err(InterpError { message: "repeat-while condition must be Bool".to_string() }),
                    }
                }
                Ok(Flow::Normal)
            }

            Stmt::For { var, range, body, .. } => {
                let (start, end) = match self.eval_range(range)? {
                    Some((s, e)) => (s, e),
                    None => return Ok(Flow::Normal),
                };
                for i in start..end {
                    self.current_scope().insert(var.clone(), Value::Int(i));
                    match self.exec_block(body)? {
                        Flow::Break => break,
                        Flow::Continue => continue,
                        Flow::Return(v) => return Ok(Flow::Return(v)),
                        Flow::Normal => {}
                    }
                }
                Ok(Flow::Normal)
            }

            Stmt::Break { .. } => Ok(Flow::Break),
            Stmt::Continue { .. } => Ok(Flow::Continue),

            Stmt::Guard { cond, else_block, .. } => {
                let c = self.eval_expr(cond)?;
                match c {
                    Value::Bool(true) => Ok(Flow::Normal),
                    Value::Bool(false) => self.exec_block(else_block),
                    _ => Err(InterpError { message: "guard condition must be Bool".to_string() }),
                }
            }

            Stmt::Switch { subject, cases, default, .. } => {
                let subj_val = self.eval_expr(subject)?;
                for case in cases {
                    if self.match_patterns(&case.patterns, &subj_val)? {
                        return self.exec_block(&case.body);
                    }
                }
                if let Some(default_block) = default {
                    return self.exec_block(default_block);
                }
                Ok(Flow::Normal)
            }

            Stmt::Expr { expr, .. } => {
                self.eval_expr(expr)?;
                Ok(Flow::Normal)
            }
        }
    }

    fn match_patterns(&mut self, patterns: &[SwitchPattern], value: &Value) -> Result<bool, InterpError> {
        for pattern in patterns {
            if self.match_pattern(pattern, value)? {
                return Ok(true);
            }
        }
        Ok(false)
    }

    fn match_pattern(&mut self, pattern: &SwitchPattern, value: &Value) -> Result<bool, InterpError> {
        match pattern {
            SwitchPattern::Wildcard => Ok(true),
            SwitchPattern::Value(expr) => {
                let v = self.eval_expr(expr)?;
                Ok(self.values_equal(value, &v))
            }
            SwitchPattern::Range(start_expr, end_expr, inclusive) => {
                let s = self.eval_expr(start_expr)?;
                let e = self.eval_expr(end_expr)?;
                match (value, s, e) {
                    (Value::Int(x), Value::Int(a), Value::Int(b)) => {
                        if *inclusive {
                            Ok(*x >= a && *x <= b)
                        } else {
                            Ok(*x >= a && *x < b)
                        }
                    }
                    _ => Err(InterpError { message: "range pattern requires Int".to_string() }),
                }
            }
            SwitchPattern::Bind(name) => {
                self.current_scope().insert(name.clone(), value.clone());
                Ok(true)
            }
            SwitchPattern::EnumCase { enum_name, case_name, bindings } => {
                match value {
                    Value::Enum { name, case, associated } => {
                        if enum_name.as_ref().map_or(true, |en| en == name) && case_name == case {
                            for (i, bind_name) in bindings.iter().enumerate() {
                                if i < associated.len() {
                                    self.current_scope().insert(bind_name.clone(), associated[i].clone());
                                }
                            }
                            Ok(true)
                        } else {
                            Ok(false)
                        }
                    }
                    _ => Ok(false),
                }
            }
        }
    }

    fn exec_block(&mut self, block: &Block) -> Result<Flow, InterpError> {
        self.scopes.push(HashMap::new());
        let result = self.exec_block_inner(block);
        self.scopes.pop();
        result
    }

    fn exec_block_inner(&mut self, block: &Block) -> Result<Flow, InterpError> {
        for stmt in &block.stmts {
            match self.exec_stmt(stmt)? {
                Flow::Normal => {}
                flow => return Ok(flow),
            }
        }
        Ok(Flow::Normal)
    }

    fn eval_range(&mut self, range: &Expr) -> Result<Option<(i64, i64)>, InterpError> {
        match range {
            Expr::Range { start, end, inclusive, .. } => {
                let s = self.eval_expr(start)?;
                let e = self.eval_expr(end)?;
                match (s, e) {
                    (Value::Int(a), Value::Int(b)) => {
                        let end_val = if *inclusive { b + 1 } else { b };
                        Ok(Some((a, end_val)))
                    }
                    _ => Err(InterpError { message: "range bounds must be Int".to_string() }),
                }
            }
            Expr::Ident { name, .. } => {
                let v = self.lookup(name).cloned().ok_or_else(|| InterpError {
                    message: format!("undefined variable '{}'", name),
                })?;
                match v {
                    Value::Array(arr) => {
                        if arr.is_empty() {
                            Ok(None)
                        } else {
                            Ok(Some((0, arr.len() as i64)))
                        }
                    }
                    _ => Err(InterpError { message: "for loop expects a range or array".to_string() }),
                }
            }
            _ => Err(InterpError { message: "for loop expects a range expression".to_string() }),
        }
    }

    fn eval_expr(&mut self, expr: &Expr) -> Result<Value, InterpError> {
        match expr {
            Expr::Int { value, .. } => Ok(Value::Int(*value)),
            Expr::Float { value, .. } => Ok(Value::Double(*value)),
            Expr::Bool { value, .. } => Ok(Value::Bool(*value)),
            Expr::String { value, .. } => Ok(Value::Str(value.clone())),
            Expr::Nil { .. } => Ok(Value::Optional(None)),
            Expr::Ident { name, .. } => {
                self.lookup(name).cloned().ok_or_else(|| InterpError {
                    message: format!("undefined variable '{}'", name),
                })
            }

            Expr::StringInterp { parts, .. } => {
                let mut result = String::new();
                for part in parts {
                    match part {
                        InterpPart::Str(s) => result.push_str(s),
                        InterpPart::Expr(e) => {
                            let v = self.eval_expr(e)?;
                            result.push_str(&self.value_to_string(&v));
                        }
                    }
                }
                Ok(Value::Str(result))
            }

            Expr::Binary { op, left, right, .. } => {
                let l = self.eval_expr(left)?;
                let r = self.eval_expr(right)?;
                self.eval_binary(op, l, r)
            }

            Expr::Unary { op, operand, .. } => {
                let v = self.eval_expr(operand)?;
                match op {
                    UnaryOp::Not => match v {
                        Value::Bool(b) => Ok(Value::Bool(!b)),
                        _ => Err(InterpError { message: "! expects Bool".to_string() }),
                    },
                    UnaryOp::Neg => match v {
                        Value::Int(n) => Ok(Value::Int(-n)),
                        Value::Double(n) => Ok(Value::Double(-n)),
                        _ => Err(InterpError { message: "- expects number".to_string() }),
                    },
                }
            }

            Expr::Call { callee, args, .. } => {
                let func_name = match callee.as_ref() {
                    Expr::Ident { name, .. } => name.clone(),
                    _ => return Err(InterpError { message: "callee must be an identifier".to_string() }),
                };

                let mut arg_values = Vec::new();
                for a in args {
                    arg_values.push(self.eval_expr(a)?);
                }

                if func_name == "print" {
                    return self.builtin_print(&arg_values);
                }

                let func = self.functions.get(&func_name).cloned().ok_or_else(|| {
                    InterpError {
                        message: format!("undefined function '{}'", func_name),
                    }
                })?;

                self.call_function(&func, arg_values)
            }

            Expr::Range { .. } => Err(InterpError { message: "range expression cannot be evaluated as a value".to_string() }),

            Expr::MemberAccess { object, field, .. } => {
                let obj = self.eval_expr(object)?;
                match obj {
                    Value::Struct(fields) => {
                        fields.get(field).cloned().ok_or_else(|| InterpError {
                            message: format!("no field '{}' on struct", field),
                        })
                    }
                    _ => Err(InterpError { message: "member access requires a struct value".to_string() }),
                }
            }

            Expr::StructInit { name, fields, .. } => {
                let struct_decl = self.structs.get(name).cloned().ok_or_else(|| {
                    InterpError {
                        message: format!("undefined struct '{}'", name),
                    }
                })?;

                let mut init_fields = HashMap::new();
                for (field_name, field_expr) in fields {
                    let value = self.eval_expr(field_expr)?;
                    let decl_field = struct_decl.fields.iter().find(|f| &f.name == field_name);
                    if decl_field.is_none() {
                        return Err(InterpError {
                            message: format!("struct '{}' has no field '{}'", name, field_name),
                        });
                    }
                    init_fields.insert(field_name.clone(), value);
                }

                for decl_field in &struct_decl.fields {
                    if !init_fields.contains_key(&decl_field.name) {
                        return Err(InterpError {
                            message: format!(
                                "missing field '{}' in struct '{}' initializer",
                                decl_field.name, name
                            ),
                        });
                    }
                }

                Ok(Value::Struct(init_fields))
            }

            Expr::Tuple { elements, .. } => {
                let mut values = Vec::new();
                for e in elements {
                    values.push(self.eval_expr(e)?);
                }
                Ok(Value::Tuple(values))
            }

            Expr::TupleIndex { object, index, .. } => {
                let obj = self.eval_expr(object)?;
                match obj {
                    Value::Tuple(values) => {
                        values.get(*index).cloned().ok_or_else(|| InterpError {
                            message: format!("tuple index {} out of bounds", index),
                        })
                    }
                    _ => Err(InterpError { message: "tuple index requires a tuple".to_string() }),
                }
            }

            Expr::ArrayLiteral { elements, .. } => {
                let mut values = Vec::new();
                for e in elements {
                    values.push(self.eval_expr(e)?);
                }
                Ok(Value::Array(values))
            }

            Expr::DictLiteral { entries, .. } => {
                let mut dict = HashMap::new();
                for (key_expr, val_expr) in entries {
                    let key = self.eval_expr(key_expr)?;
                    let val = self.eval_expr(val_expr)?;
                    let key_str = self.value_to_string(&key);
                    dict.insert(key_str, val);
                }
                Ok(Value::Dict(dict))
            }

            Expr::Subscript { object, index, .. } => {
                let obj = self.eval_expr(object)?;
                let idx = self.eval_expr(index)?;
                match (obj, idx) {
                    (Value::Array(arr), Value::Int(i)) => {
                        if i < 0 || i as usize >= arr.len() {
                            return Err(InterpError { message: format!("array index {} out of bounds", i) });
                        }
                        Ok(arr[i as usize].clone())
                    }
                    (Value::Dict(dict), Value::Str(key)) => {
                        Ok(dict.get(&key).cloned().unwrap_or(Value::Optional(None)))
                    }
                    (Value::Dict(dict), Value::Int(key)) => {
                        Ok(dict.get(&key.to_string()).cloned().unwrap_or(Value::Optional(None)))
                    }
                    _ => Err(InterpError { message: "subscript requires array or dictionary".to_string() }),
                }
            }

            Expr::ForceUnwrap { operand, .. } => {
                let v = self.eval_expr(operand)?;
                match v {
                    Value::Optional(Some(inner)) => Ok(*inner),
                    Value::Optional(None) => Err(InterpError { message: "force unwrap of nil".to_string() }),
                    _ => Ok(v),
                }
            }

            Expr::EnumCase { enum_name, case_name, associated, .. } => {
                let mut assoc_values = Vec::new();
                for a in associated {
                    assoc_values.push(self.eval_expr(a)?);
                }

                let name = if let Some(n) = enum_name {
                    n.clone()
                } else {
                    let mut found = None;
                    for (enum_name, decl) in &self.enums {
                        if decl.cases.iter().any(|c| &c.name == case_name) {
                            found = Some(enum_name.clone());
                            break;
                        }
                    }
                    found.ok_or_else(|| InterpError {
                        message: format!("cannot find enum with case '{}'", case_name),
                    })?
                };

                Ok(Value::Enum {
                    name,
                    case: case_name.clone(),
                    associated: assoc_values,
                })
            }
        }
    }

    fn eval_binary(&self, op: &BinaryOp, l: Value, r: Value) -> Result<Value, InterpError> {
        match op {
            BinaryOp::Add => match (l, r) {
                (Value::Int(a), Value::Int(b)) => Ok(Value::Int(a + b)),
                (Value::Double(a), Value::Double(b)) => Ok(Value::Double(a + b)),
                (Value::Double(a), Value::Int(b)) => Ok(Value::Double(a + b as f64)),
                (Value::Int(a), Value::Double(b)) => Ok(Value::Double(a as f64 + b)),
                (Value::Str(a), Value::Str(b)) => Ok(Value::Str(a + &b)),
                (Value::Str(a), Value::Int(b)) => Ok(Value::Str(a + &b.to_string())),
                (Value::Int(a), Value::Str(b)) => Ok(Value::Str(a.to_string() + &b)),
                (Value::Str(a), Value::Double(b)) => Ok(Value::Str(a + &b.to_string())),
                (Value::Double(a), Value::Str(b)) => Ok(Value::Str(a.to_string() + &b)),
                _ => Err(InterpError { message: "type mismatch in +".to_string() }),
            },
            BinaryOp::Sub => match (l, r) {
                (Value::Int(a), Value::Int(b)) => Ok(Value::Int(a - b)),
                (Value::Double(a), Value::Double(b)) => Ok(Value::Double(a - b)),
                (Value::Double(a), Value::Int(b)) => Ok(Value::Double(a - b as f64)),
                (Value::Int(a), Value::Double(b)) => Ok(Value::Double(a as f64 - b)),
                _ => Err(InterpError { message: "type mismatch in -".to_string() }),
            },
            BinaryOp::Mul => match (l, r) {
                (Value::Int(a), Value::Int(b)) => Ok(Value::Int(a * b)),
                (Value::Double(a), Value::Double(b)) => Ok(Value::Double(a * b)),
                (Value::Double(a), Value::Int(b)) => Ok(Value::Double(a * b as f64)),
                (Value::Int(a), Value::Double(b)) => Ok(Value::Double(a as f64 * b)),
                _ => Err(InterpError { message: "type mismatch in *".to_string() }),
            },
            BinaryOp::Div => match (l, r) {
                (Value::Int(a), Value::Int(b)) => {
                    if b == 0 {
                        return Err(InterpError { message: "division by zero".to_string() });
                    }
                    Ok(Value::Int(a / b))
                }
                (Value::Double(a), Value::Double(b)) => {
                    if b == 0.0 {
                        return Err(InterpError { message: "division by zero".to_string() });
                    }
                    Ok(Value::Double(a / b))
                }
                (Value::Double(a), Value::Int(b)) => {
                    if b == 0 {
                        return Err(InterpError { message: "division by zero".to_string() });
                    }
                    Ok(Value::Double(a / b as f64))
                }
                (Value::Int(a), Value::Double(b)) => {
                    if b == 0.0 {
                        return Err(InterpError { message: "division by zero".to_string() });
                    }
                    Ok(Value::Double(a as f64 / b))
                }
                _ => Err(InterpError { message: "type mismatch in /".to_string() }),
            },
            BinaryOp::Mod => match (l, r) {
                (Value::Int(a), Value::Int(b)) => {
                    if b == 0 {
                        return Err(InterpError { message: "modulo by zero".to_string() });
                    }
                    Ok(Value::Int(a % b))
                }
                _ => Err(InterpError { message: "type mismatch in %".to_string() }),
            },
            BinaryOp::Eq => Ok(Value::Bool(self.values_equal(&l, &r))),
            BinaryOp::Ne => Ok(Value::Bool(!self.values_equal(&l, &r))),
            BinaryOp::Lt => match (l, r) {
                (Value::Int(a), Value::Int(b)) => Ok(Value::Bool(a < b)),
                (Value::Double(a), Value::Double(b)) => Ok(Value::Bool(a < b)),
                (Value::Double(a), Value::Int(b)) => Ok(Value::Bool(a < b as f64)),
                (Value::Int(a), Value::Double(b)) => Ok(Value::Bool((a as f64) < b)),
                _ => Err(InterpError { message: "type mismatch in <".to_string() }),
            },
            BinaryOp::Gt => match (l, r) {
                (Value::Int(a), Value::Int(b)) => Ok(Value::Bool(a > b)),
                (Value::Double(a), Value::Double(b)) => Ok(Value::Bool(a > b)),
                (Value::Double(a), Value::Int(b)) => Ok(Value::Bool(a > b as f64)),
                (Value::Int(a), Value::Double(b)) => Ok(Value::Bool((a as f64) > b)),
                _ => Err(InterpError { message: "type mismatch in >".to_string() }),
            },
            BinaryOp::Le => match (l, r) {
                (Value::Int(a), Value::Int(b)) => Ok(Value::Bool(a <= b)),
                (Value::Double(a), Value::Double(b)) => Ok(Value::Bool(a <= b)),
                (Value::Double(a), Value::Int(b)) => Ok(Value::Bool(a <= b as f64)),
                (Value::Int(a), Value::Double(b)) => Ok(Value::Bool((a as f64) <= b)),
                _ => Err(InterpError { message: "type mismatch in <=".to_string() }),
            },
            BinaryOp::Ge => match (l, r) {
                (Value::Int(a), Value::Int(b)) => Ok(Value::Bool(a >= b)),
                (Value::Double(a), Value::Double(b)) => Ok(Value::Bool(a >= b)),
                (Value::Double(a), Value::Int(b)) => Ok(Value::Bool(a >= b as f64)),
                (Value::Int(a), Value::Double(b)) => Ok(Value::Bool((a as f64) >= b)),
                _ => Err(InterpError { message: "type mismatch in >=".to_string() }),
            },
            BinaryOp::And => match (l, r) {
                (Value::Bool(a), Value::Bool(b)) => Ok(Value::Bool(a && b)),
                _ => Err(InterpError { message: "type mismatch in &&".to_string() }),
            },
            BinaryOp::Or => match (l, r) {
                (Value::Bool(a), Value::Bool(b)) => Ok(Value::Bool(a || b)),
                _ => Err(InterpError { message: "type mismatch in ||".to_string() }),
            },
        }
    }

    fn values_equal(&self, a: &Value, b: &Value) -> bool {
        match (a, b) {
            (Value::Int(x), Value::Int(y)) => x == y,
            (Value::Double(x), Value::Double(y)) => x == y,
            (Value::Double(x), Value::Int(y)) => *x == *y as f64,
            (Value::Int(x), Value::Double(y)) => *x as f64 == *y,
            (Value::Bool(x), Value::Bool(y)) => x == y,
            (Value::Str(x), Value::Str(y)) => x == y,
            (Value::Char(x), Value::Char(y)) => x == y,
            (Value::Void, Value::Void) => true,
            (Value::Optional(None), Value::Optional(None)) => true,
            (Value::Optional(Some(a)), Value::Optional(Some(b))) => self.values_equal(a, b),
            (Value::Struct(a), Value::Struct(b)) => {
                if a.len() != b.len() {
                    return false;
                }
                a.iter().all(|(k, v)| b.get(k).map_or(false, |bv| self.values_equal(v, bv)))
            }
            (Value::Tuple(a), Value::Tuple(b)) => {
                if a.len() != b.len() {
                    return false;
                }
                a.iter().zip(b.iter()).all(|(x, y)| self.values_equal(x, y))
            }
            (Value::Array(a), Value::Array(b)) => {
                if a.len() != b.len() {
                    return false;
                }
                a.iter().zip(b.iter()).all(|(x, y)| self.values_equal(x, y))
            }
            (Value::Enum { name: an, case: ac, .. }, Value::Enum { name: bn, case: bc, .. }) => {
                an == bn && ac == bc
            }
            _ => false,
        }
    }

    fn value_to_string(&self, v: &Value) -> String {
        match v {
            Value::Int(n) => n.to_string(),
            Value::Double(n) => {
                if n.fract() == 0.0 {
                    format!("{:.1}", n)
                } else {
                    n.to_string()
                }
            }
            Value::Bool(b) => b.to_string(),
            Value::Str(s) => s.clone(),
            Value::Char(c) => c.to_string(),
            Value::Void => "void".to_string(),
            Value::Optional(None) => "nil".to_string(),
            Value::Optional(Some(inner)) => self.value_to_string(inner),
            Value::Struct(fields) => {
                let mut parts = Vec::new();
                for (k, v) in fields {
                    let val_str = match v {
                        Value::Str(s) => format!("\"{}\"", s),
                        _ => self.value_to_string(v),
                    };
                    parts.push(format!("{}: {}", k, val_str));
                }
                format!("{{{}}}", parts.join(", "))
            }
            Value::Tuple(values) => {
                let parts: Vec<String> = values.iter().map(|v| self.value_to_string(v)).collect();
                format!("({})", parts.join(", "))
            }
            Value::Array(values) => {
                let parts: Vec<String> = values.iter().map(|v| match v {
                    Value::Str(s) => format!("\"{}\"", s),
                    _ => self.value_to_string(v),
                }).collect();
                format!("[{}]", parts.join(", "))
            }
            Value::Dict(entries) => {
                let mut parts = Vec::new();
                for (k, v) in entries {
                    let val_str = match v {
                        Value::Str(s) => format!("\"{}\"", s),
                        _ => self.value_to_string(v),
                    };
                    parts.push(format!("\"{}\": {}", k, val_str));
                }
                format!("[{}]", parts.join(", "))
            }
            Value::Enum { name, case, associated } => {
                if associated.is_empty() {
                    format!("{}.{}", name, case)
                } else {
                    let parts: Vec<String> = associated.iter().map(|v| self.value_to_string(v)).collect();
                    format!("{}.{}({})", name, case, parts.join(", "))
                }
            }
        }
    }

    fn builtin_print(&self, args: &[Value]) -> Result<Value, InterpError> {
        if args.len() != 1 {
            return Err(InterpError { message: "print expects exactly 1 argument".to_string() });
        }
        println!("{}", self.value_to_string(&args[0]));
        Ok(Value::Void)
    }

    fn call_function(&mut self, func: &FuncDecl, args: Vec<Value>) -> Result<Value, InterpError> {
        if args.len() != func.params.len() {
            return Err(InterpError {
                message: format!(
                    "function '{}' expects {} arguments, got {}",
                    func.name,
                    func.params.len(),
                    args.len()
                ),
            });
        }

        let mut scope: HashMap<String, Value> = HashMap::new();
        for (param, value) in func.params.iter().zip(args.into_iter()) {
            scope.insert(param.name.clone(), value);
        }

        self.scopes.push(scope);
        let result = self.exec_block_inner(&func.body);
        self.scopes.pop();

        match result? {
            Flow::Return(v) => Ok(v),
            _ => Ok(Value::Void),
        }
    }
}
