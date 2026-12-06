use gear_ast::*;
use std::collections::HashMap;

struct CBackend {
    out: String,
    temp_counter: usize,
    func_types: HashMap<String, Type>,
    var_types: HashMap<String, Type>,
}

impl CBackend {
    fn new() -> Self {
        Self {
            out: String::new(),
            temp_counter: 0,
            func_types: HashMap::new(),
            var_types: HashMap::new(),
        }
    }

    fn gen_temp(&mut self) -> String {
        let name = format!("tmp{}", self.temp_counter);
        self.temp_counter += 1;
        name
    }

    fn c_type(ty: &Type) -> &'static str {
        match ty {
            Type::String => "char*",
            Type::Int => "int",
            Type::Bool => "int",
            Type::Void => "void",
        }
    }

    fn expr_type(&self, expr: &Expr) -> Option<Type> {
        match expr {
            Expr::Int { .. } => Some(Type::Int),
            Expr::Bool { .. } => Some(Type::Bool),
            Expr::String { .. } => Some(Type::String),
            Expr::Ident { name, .. } => self.var_types.get(name).cloned(),
            Expr::Call { callee, .. } => {
                if let Expr::Ident { name, .. } = callee.as_ref() {
                    if name == "print" {
                        Some(Type::Void)
                    } else {
                        self.func_types.get(name).cloned()
                    }
                } else {
                    None
                }
            }
            Expr::Binary { op, left, right, .. } => {
                if op.is_comparison() || op.is_logical() {
                    Some(Type::Bool)
                } else if *op == BinaryOp::Add {
                    let lt = self.expr_type(left);
                    let rt = self.expr_type(right);
                    if lt == Some(Type::String) || rt == Some(Type::String) {
                        Some(Type::String)
                    } else {
                        Some(Type::Int)
                    }
                } else {
                    Some(Type::Int)
                }
            }
            Expr::Unary { op, operand, .. } => match op {
                UnaryOp::Not => Some(Type::Bool),
                UnaryOp::Neg => self.expr_type(operand).or(Some(Type::Int)),
            },
            Expr::Range { .. } => None,
        }
    }

    fn generate(&mut self, program: &Program) -> String {
        self.out.push_str("#include <stdio.h>\n");
        self.out.push_str("#include <stdlib.h>\n");
        self.out.push_str("#include <string.h>\n\n");

        for item in &program.items {
            if let Item::Func(func) = item {
                let ret_ty = func.return_type.clone().unwrap_or(Type::Void);
                self.func_types.insert(func.name.clone(), ret_ty);
            }
        }

        let mut main_stmts: Vec<Stmt> = Vec::new();
        for item in &program.items {
            match item {
                Item::Func(func) => {
                    self.gen_func(func);
                    self.out.push_str("\n");
                }
                Item::Stmt(stmt) => {
                    main_stmts.push(stmt.clone());
                }
            }
        }

        self.out.push_str("int main(void) {\n");
        for stmt in &main_stmts {
            self.gen_stmt(stmt, 1);
        }
        self.out.push_str("    return 0;\n");
        self.out.push_str("}\n");

        self.out.clone()
    }

    fn gen_func(&mut self, func: &FuncDecl) {
        let ret_type = match &func.return_type {
            Some(ty) => Self::c_type(ty),
            None => "void",
        };

        self.out.push_str(&format!("{} {}(", ret_type, func.name));

        let params: Vec<String> = func
            .params
            .iter()
            .map(|p| format!("{} {}", Self::c_type(&p.ty), p.name))
            .collect();

        self.out.push_str(&params.join(", "));
        self.out.push_str(") {\n");

        for p in &func.params {
            self.var_types.insert(p.name.clone(), p.ty.clone());
        }

        for stmt in &func.body.stmts {
            self.gen_stmt(stmt, 1);
        }

        self.var_types.clear();
        self.out.push_str("}\n");
    }

    fn gen_stmt(&mut self, stmt: &Stmt, indent: usize) {
        match stmt {
            Stmt::Let { name, ty, value, .. } | Stmt::Var { name, ty, value, .. } => {
                self.gen_var_decl(name, ty, value, indent);
            }
            Stmt::Assign { target, op, value, .. } => {
                let pad = "    ".repeat(indent);
                let target_str = self.gen_expr(target, indent);
                let value_str = self.gen_expr(value, indent);
                let op_str = match op {
                    AssignOp::Assign => "=",
                    AssignOp::AddAssign => "+=",
                    AssignOp::SubAssign => "-=",
                    AssignOp::MulAssign => "*=",
                    AssignOp::DivAssign => "/=",
                };
                self.out.push_str(&format!("{}{} {} {};\n", pad, target_str, op_str, value_str));
            }
            Stmt::Return { value, .. } => {
                let pad = "    ".repeat(indent);
                let expr_str = self.gen_expr(value, indent);
                self.out.push_str(&format!("{}return {};\n", pad, expr_str));
            }
            Stmt::If { cond, then_block, else_block, .. } => {
                let pad = "    ".repeat(indent);
                let cond_str = self.gen_expr(cond, indent);
                self.out.push_str(&format!("{}if ({}) {{\n", pad, cond_str));
                for s in &then_block.stmts {
                    self.gen_stmt(s, indent + 1);
                }
                self.out.push_str(&format!("{}}}\n", pad));
                if let Some(else_blk) = else_block {
                    self.out.push_str(&format!("{}else {{\n", pad));
                    for s in &else_blk.stmts {
                        self.gen_stmt(s, indent + 1);
                    }
                    self.out.push_str(&format!("{}}}\n", pad));
                }
            }
            Stmt::While { cond, body, .. } => {
                let pad = "    ".repeat(indent);
                let cond_str = self.gen_expr(cond, indent);
                self.out.push_str(&format!("{}while ({}) {{\n", pad, cond_str));
                for s in &body.stmts {
                    self.gen_stmt(s, indent + 1);
                }
                self.out.push_str(&format!("{}}}\n", pad));
            }
            Stmt::For { var, range, body, .. } => {
                self.gen_for(var, range, body, indent);
            }
            Stmt::Break { .. } => {
                let pad = "    ".repeat(indent);
                self.out.push_str(&format!("{}break;\n", pad));
            }
            Stmt::Continue { .. } => {
                let pad = "    ".repeat(indent);
                self.out.push_str(&format!("{}continue;\n", pad));
            }
            Stmt::Guard { cond, else_block, .. } => {
                let pad = "    ".repeat(indent);
                let cond_str = self.gen_expr(cond, indent);
                self.out.push_str(&format!("{}if (!({})) {{\n", pad, cond_str));
                for s in &else_block.stmts {
                    self.gen_stmt(s, indent + 1);
                }
                self.out.push_str(&format!("{}}}\n", pad));
            }
            Stmt::Expr { expr, .. } => {
                self.gen_expr_stmt(expr, indent);
            }
        }
    }

    fn gen_var_decl(&mut self, name: &str, ty: &Option<Type>, value: &Expr, indent: usize) {
        let pad = "    ".repeat(indent);
        let inferred_ty = ty.clone().unwrap_or_else(|| {
            self.expr_type(value).unwrap_or(Type::Int)
        });
        self.var_types.insert(name.to_string(), inferred_ty.clone());
        let c_ty = Self::c_type(&inferred_ty);
        let expr_str = self.gen_expr(value, indent);
        self.out.push_str(&format!("{}{} {} = {};\n", pad, c_ty, name, expr_str));
    }

    fn gen_for(&mut self, var: &str, range: &Expr, body: &Block, indent: usize) {
        let pad = "    ".repeat(indent);

        if let Expr::Range { start, end, inclusive, .. } = range {
            let start_str = self.gen_expr(start, indent);
            let end_str = self.gen_expr(end, indent);
            let cmp_op = if *inclusive { "<=" } else { "<" };

            self.var_types.insert(var.to_string(), Type::Int);

            self.out.push_str(&format!(
                "{}for (int {} = {}; {} {} {}; {}++) {{\n",
                pad, var, start_str, var, cmp_op, end_str, var
            ));
            for s in &body.stmts {
                self.gen_stmt(s, indent + 1);
            }
            self.out.push_str(&format!("{}}}\n", pad));
        } else {
            self.out.push_str(&format!(
                "{}/* for: non-range iteration not supported */\n", pad
            ));
        }
    }

    fn gen_expr_stmt(&mut self, expr: &Expr, indent: usize) {
        let pad = "    ".repeat(indent);

        if let Expr::Call { callee, args, .. } = expr {
            if let Expr::Ident { name, .. } = callee.as_ref() {
                if name == "print" {
                    let arg = &args[0];
                    let arg_str = self.gen_expr(arg, indent);
                    let arg_ty = self.expr_type(arg);
                    match arg_ty {
                        Some(Type::String) => {
                            self.out.push_str(&format!("{}printf(\"%s\\n\", {});\n", pad, arg_str));
                        }
                        _ => {
                            self.out.push_str(&format!("{}printf(\"%d\\n\", {});\n", pad, arg_str));
                        }
                    }
                    return;
                }
            }
        }

        let expr_str = self.gen_expr(expr, indent);
        self.out.push_str(&format!("{}{};\n", pad, expr_str));
    }

    fn gen_expr(&mut self, expr: &Expr, indent: usize) -> String {
        let pad = "    ".repeat(indent);
        match expr {
            Expr::Int { value, .. } => format!("{}", value),
            Expr::Bool { value, .. } => {
                if *value { "1".to_string() } else { "0".to_string() }
            }
            Expr::String { value, .. } => {
                format!("\"{}\"", escape_c_string(value))
            }
            Expr::Ident { name, .. } => name.clone(),
            Expr::Binary { op, left, right, .. } => {
                let is_string = *op == BinaryOp::Add && {
                    let lt = self.expr_type(left);
                    let rt = self.expr_type(right);
                    lt == Some(Type::String) || rt == Some(Type::String)
                };

                if is_string {
                    let left_str = self.gen_expr(left, indent);
                    let right_str = self.gen_expr(right, indent);
                    let tmp = self.gen_temp();
                    self.out.push_str(&format!(
                        "{}char* {} = malloc(strlen({}) + strlen({}) + 1);\n",
                        pad, tmp, left_str, right_str
                    ));
                    self.out.push_str(&format!("{}strcpy({}, {});\n", pad, tmp, left_str));
                    self.out.push_str(&format!("{}strcat({}, {});\n", pad, tmp, right_str));
                    tmp
                } else {
                    let left_str = self.gen_expr(left, indent);
                    let right_str = self.gen_expr(right, indent);
                    let op_str = match op {
                        BinaryOp::Add => "+",
                        BinaryOp::Sub => "-",
                        BinaryOp::Mul => "*",
                        BinaryOp::Div => "/",
                        BinaryOp::Eq => "==",
                        BinaryOp::Ne => "!=",
                        BinaryOp::Lt => "<",
                        BinaryOp::Gt => ">",
                        BinaryOp::Le => "<=",
                        BinaryOp::Ge => ">=",
                        BinaryOp::And => "&&",
                        BinaryOp::Or => "||",
                    };
                    format!("({} {} {})", left_str, op_str, right_str)
                }
            }
            Expr::Unary { op, operand, .. } => {
                let operand_str = self.gen_expr(operand, indent);
                match op {
                    UnaryOp::Not => format!("(!{})", operand_str),
                    UnaryOp::Neg => format!("(-{})", operand_str),
                }
            }
            Expr::Call { callee, args, .. } => {
                let callee_str = self.gen_expr(callee, indent);
                let args_str: Vec<String> =
                    args.iter().map(|a| self.gen_expr(a, indent)).collect();
                format!("{}({})", callee_str, args_str.join(", "))
            }
            Expr::Range { .. } => "/* range */".to_string(),
        }
    }
}

fn escape_c_string(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            _ => out.push(c),
        }
    }
    out
}

pub fn generate(program: &Program) -> String {
    let mut backend = CBackend::new();
    backend.generate(program)
}
