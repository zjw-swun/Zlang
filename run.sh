#!/bin/bash
# Z 语言编译器运行脚本

export LLVM_SYS_210_PREFIX=/opt/homebrew/opt/llvm@21

# 如果没有编译过，先编译
if [ ! -f "./target/release/S" ]; then
    echo "首次运行，正在编译..."
    cargo build --release
fi

# 运行编译器
./target/release/S "$@"
