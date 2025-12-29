// src/main.rs
use clap::Parser as ClapParser;
use chumsky::Parser;

use std::fs;
use std::path::PathBuf;
use anyhow::Result;

// 引入模块
mod ast;
mod parser;
mod codegen; // 复用之前的 codegen

#[derive(ClapParser)]
#[command(name = "Z Compiler")]
struct Cli {
    /// 源代码文件路径 (.z)
    input: PathBuf,

    /// 是否只打印 AST 而不运行
    #[arg(long)]
    ast: bool,

    /// 是否打印生成的 IR
    #[arg(long)]
    ir: bool,
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    // 1. 读取文件内容
    let src = fs::read_to_string(&cli.input)
        .map_err(|e| anyhow::anyhow!("无法读取文件 {:?}: {}", cli.input, e))?;

    // 2. 解析源码 -> AST
    let result = parser::parser().parse(src.as_str());
    let (program, errors) = result.into_output_errors();

    // 处理解析错误
    if !errors.is_empty() {
        for err in errors {
            println!("Parse Error: {:?}", err);
        }
        return Ok(());
    }

    // 如果解析成功
    let program = program.unwrap();
    if cli.ast {
        println!("{:#?}", program);
        return Ok(());
    }

    // 3. 编译 AST -> LLVM IR
    use inkwell::context::Context;
    let context = Context::create();
    let module = context.create_module("z_main");
    let builder = context.create_builder();

    {
        let mut compiler = codegen::Compiler {
            context: &context,
            builder: &builder,
            module: &module,
            variables: std::collections::HashMap::new(),
        };

        println!("正在声明 {} 个函数...", program.len());
        for func in &program {
            compiler.declare_fn(func);
        }

        println!("正在编译 {} 个函数...", program.len());
        for func in &program {
            compiler.compile_fn(func);
        }
    }

    if cli.ir {
        println!("=== Generated LLVM IR ===");
        module.print_to_stderr();
    }

    // 4. JIT 运行 (尝试寻找 main 函数并执行)
    // 假设 main 函数签名是 fn main() -> f64 (无参数)
    let execution_engine = module.create_jit_execution_engine(inkwell::OptimizationLevel::None).unwrap();

    unsafe {
        // Z语言的 main 可以在文件中定义为 fn main() { ... }
        match execution_engine.get_function::<unsafe extern "C" fn() -> f64>("main") {
            Ok(func) => {
                let ret = func.call();
                println!("--------------------------------");
                println!("Run Result: {}", ret);
                println!("--------------------------------");
            },
            Err(_) => {
                println!("编译成功，但未找到 'main' 函数入口，无法运行。");
            }
        }
    }

    Ok(())
}