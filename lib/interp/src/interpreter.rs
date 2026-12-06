use std::collections::HashMap;
use gear_ast::*;

#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Int(i64),
    Bool(bool),
    Str(String),
    Void,
    Struct(HashMap<String, Value>),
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
                                    return Err(InterpError {
                                        message: format!("type mismatch in +="),
                                    });
                                }
                            }
                            (AssignOp::AddAssign, Some(Value::Str(s))) => {
                                if let Value::Str(t) = new_val {
                                    Value::Str(s + &t)
                                } else {
                                    return Err(InterpError {
                                        message: format!("type mismatch in +="),
                                    });
                                }
                            }
                            (AssignOp::SubAssign, Some(Value::Int(n))) => {
                                if let Value::Int(m) = new_val {
                                    Value::Int(n - m)
                                } else {
                                    return Err(InterpError {
                                        message: format!("type mismatch in -="),
                                    });
                                }
                            }
                            (AssignOp::MulAssign, Some(Value::Int(n))) => {
                                if let Value::Int(m) = new_val {
                                    Value::Int(n * m)
                                } else {
                                    return Err(InterpError {
                                        message: format!("type mismatch in *="),
                                    });
                                }
                            }
                            (AssignOp::DivAssign, Some(Value::Int(n))) => {
                                if let Value::Int(m) = new_val {
                                    if m == 0 {
                                        return Err(InterpError {
                                            message: "division by zero".to_string(),
                                        });
                                    }
                                    Value::Int(n / m)
                                } else {
                                    return Err(InterpError {
                                        message: format!("type mismatch in /="),
                                    });
                                }
                            }
                            (_, None) => {
                                return Err(InterpError {
                                    message: format!("undefined variable '{}'", name),
                                })
                            }
                            _ => {
                                return Err(InterpError {
                                    message: format!("type mismatch in assignment"),
                                })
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
                    _ => Err(InterpError {
                        message: "invalid assignment target".to_string(),
                    }),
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
                    _ => Err(InterpError {
                        message: "if condition must be Bool".to_string(),
                    }),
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
                        _ => {
                            return Err(InterpError {
                                message: "while condition must be Bool".to_string(),
                            })
                        }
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
                    _ => Err(InterpError {
                        message: "guard condition must be Bool".to_string(),
                    }),
                }
            }

            Stmt::Expr { expr, .. } => {
                self.eval_expr(expr)?;
                Ok(Flow::Normal)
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
                    _ => Err(InterpError {
                        message: "range bounds must be Int".to_string(),
                    }),
                }
            }
            _ => Err(InterpError {
                message: "for loop expects a range expression".to_string(),
            }),
        }
    }

    fn eval_expr(&mut self, expr: &Expr) -> Result<Value, InterpError> {
        match expr {
            Expr::Int { value, .. } => Ok(Value::Int(*value)),
            Expr::Bool { value, .. } => Ok(Value::Bool(*value)),
            Expr::String { value, .. } => Ok(Value::Str(value.clone())),
            Expr::Ident { name, .. } => {
                self.lookup(name).cloned().ok_or_else(|| InterpError {
                    message: format!("undefined variable '{}'", name),
                })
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
                        _ => Err(InterpError {
                            message: "! expects Bool".to_string(),
                        }),
                    },
                    UnaryOp::Neg => match v {
                        Value::Int(n) => Ok(Value::Int(-n)),
                        _ => Err(InterpError {
                            message: "- expects Int".to_string(),
                        }),
                    },
                }
            }

            Expr::Call { callee, args, .. } => {
                let func_name = match callee.as_ref() {
                    Expr::Ident { name, .. } => name.clone(),
                    _ => {
                        return Err(InterpError {
                            message: "callee must be an identifier".to_string(),
                        })
                    }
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

            Expr::Range { .. } => Err(InterpError {
                message: "range expression cannot be evaluated as a value".to_string(),
            }),

            Expr::MemberAccess { object, field, .. } => {
                let obj = self.eval_expr(object)?;
                match obj {
                    Value::Struct(fields) => {
                        fields.get(field).cloned().ok_or_else(|| InterpError {
                            message: format!("no field '{}' on struct", field),
                        })
                    }
                    _ => Err(InterpError {
                        message: "member access requires a struct value".to_string(),
                    }),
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
        }
    }

    fn eval_binary(&self, op: &BinaryOp, l: Value, r: Value) -> Result<Value, InterpError> {
        match op {
            BinaryOp::Add => match (l, r) {
                (Value::Int(a), Value::Int(b)) => Ok(Value::Int(a + b)),
                (Value::Str(a), Value::Str(b)) => Ok(Value::Str(a + &b)),
                (Value::Str(a), Value::Int(b)) => Ok(Value::Str(a + &b.to_string())),
                (Value::Int(a), Value::Str(b)) => Ok(Value::Str(a.to_string() + &b)),
                _ => Err(InterpError {
                    message: "type mismatch in +".to_string(),
                }),
            },
            BinaryOp::Sub => match (l, r) {
                (Value::Int(a), Value::Int(b)) => Ok(Value::Int(a - b)),
                _ => Err(InterpError {
                    message: "type mismatch in -".to_string(),
                }),
            },
            BinaryOp::Mul => match (l, r) {
                (Value::Int(a), Value::Int(b)) => Ok(Value::Int(a * b)),
                _ => Err(InterpError {
                    message: "type mismatch in *".to_string(),
                }),
            },
            BinaryOp::Div => match (l, r) {
                (Value::Int(a), Value::Int(b)) => {
                    if b == 0 {
                        return Err(InterpError {
                            message: "division by zero".to_string(),
                        });
                    }
                    Ok(Value::Int(a / b))
                }
                _ => Err(InterpError {
                    message: "type mismatch in /".to_string(),
                }),
            },
            BinaryOp::Eq => Ok(Value::Bool(self.values_equal(&l, &r))),
            BinaryOp::Ne => Ok(Value::Bool(!self.values_equal(&l, &r))),
            BinaryOp::Lt => match (l, r) {
                (Value::Int(a), Value::Int(b)) => Ok(Value::Bool(a < b)),
                _ => Err(InterpError {
                    message: "type mismatch in <".to_string(),
                }),
            },
            BinaryOp::Gt => match (l, r) {
                (Value::Int(a), Value::Int(b)) => Ok(Value::Bool(a > b)),
                _ => Err(InterpError {
                    message: "type mismatch in >".to_string(),
                }),
            },
            BinaryOp::Le => match (l, r) {
                (Value::Int(a), Value::Int(b)) => Ok(Value::Bool(a <= b)),
                _ => Err(InterpError {
                    message: "type mismatch in <=".to_string(),
                }),
            },
            BinaryOp::Ge => match (l, r) {
                (Value::Int(a), Value::Int(b)) => Ok(Value::Bool(a >= b)),
                _ => Err(InterpError {
                    message: "type mismatch in >=".to_string(),
                }),
            },
            BinaryOp::And => match (l, r) {
                (Value::Bool(a), Value::Bool(b)) => Ok(Value::Bool(a && b)),
                _ => Err(InterpError {
                    message: "type mismatch in &&".to_string(),
                }),
            },
            BinaryOp::Or => match (l, r) {
                (Value::Bool(a), Value::Bool(b)) => Ok(Value::Bool(a || b)),
                _ => Err(InterpError {
                    message: "type mismatch in ||".to_string(),
                }),
            },
        }
    }

    fn values_equal(&self, a: &Value, b: &Value) -> bool {
        match (a, b) {
            (Value::Int(x), Value::Int(y)) => x == y,
            (Value::Bool(x), Value::Bool(y)) => x == y,
            (Value::Str(x), Value::Str(y)) => x == y,
            (Value::Void, Value::Void) => true,
            (Value::Struct(a), Value::Struct(b)) => {
                if a.len() != b.len() {
                    return false;
                }
                a.iter().all(|(k, v)| b.get(k).map_or(false, |bv| self.values_equal(v, bv)))
            }
            _ => false,
        }
    }

    fn builtin_print(&self, args: &[Value]) -> Result<Value, InterpError> {
        if args.len() != 1 {
            return Err(InterpError {
                message: "print expects exactly 1 argument".to_string(),
            });
        }
        match &args[0] {
            Value::Int(n) => println!("{}", n),
            Value::Bool(b) => println!("{}", b),
            Value::Str(s) => println!("{}", s),
            Value::Void => println!("void"),
            Value::Struct(fields) => {
                let mut parts = Vec::new();
                for (k, v) in fields {
                    let val_str = match v {
                        Value::Int(n) => n.to_string(),
                        Value::Bool(b) => b.to_string(),
                        Value::Str(s) => format!("\"{}\"", s),
                        Value::Void => "void".to_string(),
                        Value::Struct(_) => format!("<struct>"),
                    };
                    parts.push(format!("{}: {}", k, val_str));
                }
                println!("{{{}}}", parts.join(", "));
            }
        }
        Ok(Value::Void)
    }

    fn call_function(
        &mut self,
        func: &FuncDecl,
        args: Vec<Value>,
    ) -> Result<Value, InterpError> {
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
