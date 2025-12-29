// src/codegen.rs

use inkwell::context::Context;
use inkwell::builder::Builder;
use inkwell::module::Module as InkwellModule;
use inkwell::values::FloatValue;
use std::collections::HashMap;
use crate::ast::*;

pub struct Compiler<'a, 'ctx> {
    pub context: &'ctx Context,
    pub builder: &'a Builder<'ctx>,
    pub module: &'a InkwellModule<'ctx>,

    // 符号表：记录当前作用域内的变量对应的 LLVM 指针/值
    pub variables: HashMap<String, FloatValue<'ctx>>,
}

impl<'a, 'ctx> Compiler<'a, 'ctx> {

    pub fn compile_expr(&self, expr: &Expr) -> Option<FloatValue<'ctx>> {
        match expr {
            Expr::Number(n) => {
                // 生成常数：f64
                Some(self.context.f64_type().const_float(*n))
            }
            Expr::Variable(name) => {
                // 查找变量
                self.variables.get(name).cloned()
            }
            Expr::Binary(lhs, op, rhs) => {
                let l_val = self.compile_expr(lhs)?;
                let r_val = self.compile_expr(rhs)?;

                match op {
                    Op::Add => Some(self.builder.build_float_add(l_val, r_val, "tmpadd").unwrap()),
                    Op::Sub => Some(self.builder.build_float_sub(l_val, r_val, "tmpsub").unwrap()),
                    Op::Mul => Some(self.builder.build_float_mul(l_val, r_val, "tmpmul").unwrap()),
                    Op::Div => Some(self.builder.build_float_div(l_val, r_val, "tmpdiv").unwrap()),
                }
            }
            Expr::Call(name, args) => {
                let function = self.module.get_function(name)?;
                let mut compiled_args = Vec::with_capacity(args.len());

                for arg in args {
                    compiled_args.push(self.compile_expr(arg)?.into());
                }

                match self.builder.build_call(function, &compiled_args, "tmpcall")
                    .unwrap()
                    .try_as_basic_value() {
                    inkwell::values::ValueKind::Basic(v) => Some(v.into_float_value()),
                    _ => None,
                }
            }
        }
    }

    pub fn declare_fn(&self, func: &Function) {
        let f64_type = self.context.f64_type();
        let args_types = vec![f64_type.into(); func.args.len()];
        let fn_type = f64_type.fn_type(&args_types, false);
        self.module.add_function(&func.name, fn_type, None);
    }

    pub fn compile_fn(&mut self, func: &Function) {
        let function = self.module.get_function(&func.name).unwrap();

        // 2. 创建 Basic Block (基本块)
        let basic_block = self.context.append_basic_block(function, "entry");
        self.builder.position_at_end(basic_block);

        // 3. 将参数注册到变量表
        self.variables.clear();
        for (i, arg) in function.get_params().into_iter().enumerate() {
            let arg_name = &func.args[i];
            let arg_val = arg.into_float_value();
            arg_val.set_name(arg_name);
            self.variables.insert(arg_name.clone(), arg_val);
        }

        // 4. 编译函数体
        if let Some(body_val) = self.compile_expr(&func.body) {
            // 生成 return 指令
            self.builder.build_return(Some(&body_val)).unwrap();
        } else {
            // 编译失败，移除函数
            unsafe { function.delete(); }
            return;
        }

        // 可选：验证函数生成的 IR 是否合法
        if function.verify(true) {
            println!("函数 {} 编译成功！", func.name);
        } else {
            println!("函数 {} 编译出错！", func.name);
        }
    }
}