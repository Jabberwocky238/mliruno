//! `uno-mc`：对应 llvm-mc（机器码层的汇编 / 反汇编）。
//!
//! - 缺省：读汇编，逐条读进方言 op 再打印回汇编；`--show-encoding` 时每条后面附上编码（同 llvm-mc 的 `// encoding: [..]`），
//!   指向符号的 fixup 另起一行注明。
//! - `--disassemble`：读文本形式的字节（`0x20 0x40 0x00 0x91`、`[0x20,0x40,..]`，每行一段），反汇编成汇编。
//! - 标签行原样输出，伪指令（`.` 开头）暂不处理、原样输出。出错报到 stderr（`文件:行:列: error: ..`）后继续下一条，最后退出码为 1。
//!
//! - `-filetype=obj`：读整个汇编文件（每个非 `.L` 标签开始一个函数，`.globl` 的公开），经 mlirtarget 的 `ElfObject`
//!   写 ELF 目标文件（同 llvm-mc 的 `-filetype=obj`）。
//!
//! 架构由 `--triple` 选（aarch64、riscv64 / riscv32、x86_64、i386 / i686），RISC-V 扩展由 `-mattr=+c,+zbb` 选。
//! 同 llvm-mc，单横线的长选项（`-triple`、`-filetype=obj`）也认。

// 一个架构方言都没开时没有目标机器可选
#![cfg_attr(not(any(feature = "dialect-x86", feature = "dialect-aarch64", feature = "dialect-riscv")), allow(unused_variables, unreachable_code))]

use std::fs;
use std::io::{self, Read, Write};
use std::process::ExitCode;

use clap::{ArgAction, Parser};
use mliruno::context::{Context, ControlFlowGraph, StaticSingleAssignment};
use mliruno::format::dialects::func::FuncDialect;
use mliruno::format::{Dialects, Target};
use functable::MultiThreadExecutor;
use mliruno::target::{ElfObject, Memory, Module, ObjectBuilder, Target as _};

mod machine;

use machine::{Machine, RiscvExt};

/// 命令行（选项名同 llvm-mc）
#[derive(Parser)]
#[command(name = "uno-mc", about = "汇编 / 反汇编（对应 llvm-mc）", disable_help_flag = true)]
struct Cli {
    /// 目标三元组：aarch64、riscv64、riscv32、x86_64、i386 / i686（只看架构部分）
    #[arg(long = "triple", visible_alias = "arch", default_value = "aarch64")]
    triple: String,
    /// 扩展（`+c,+m`）；只认得的生效，其余忽略
    #[arg(long = "mattr", value_delimiter = ',')]
    mattr: Vec<String>,
    /// 每条指令后附编码
    #[arg(long = "show-encoding")]
    show_encoding: bool,
    /// 反汇编：输入是文本形式的字节
    #[arg(long = "disassemble", visible_alias = "disassemble")]
    disassemble: bool,
    /// RISC-V 浮点调用约定（写进 ELF e_flags）：ilp32、ilp32f、ilp32d、lp64、lp64f、lp64d；同 llvm-mc 缺省软件浮点
    #[arg(long = "target-abi")]
    target_abi: Option<String>,
    /// 输出类型：asm（缺省，汇编文本）或 obj（ELF 目标文件）
    #[arg(long = "filetype", default_value = "asm", value_parser = ["asm", "obj"])]
    filetype: String,
    /// 输出文件（缺省 stdout）
    #[arg(short = 'o', default_value = "-")]
    output: String,
    /// 显示帮助
    #[arg(long, action = ArgAction::Help)]
    help: Option<bool>,
    /// 输入文件（`-` 或缺省为 stdin）
    #[arg(default_value = "-")]
    input: String,
}

/// 一种架构：机器与它的方言
struct Arch {
    machine: Machine,
    dialects: Dialects,
    ns: &'static str,
    comment: &'static str,
}

impl Arch {
    fn new(triple: &str, mattr: &[String], abi: Option<&str>) -> Result<Self, String> {
        // RISC-V 的扩展只按 -mattr（同 llvm-mc：不给就只有基础指令集）；浮点调用约定按 -target-abi，缺省软件浮点
        let machine = Machine::new(triple, None, Some(abi.unwrap_or("")))?.with_riscv_ext(RiscvExt::from_mattr(mattr));
        let mut dialects = Dialects::new();
        machine.add_dialect(&mut dialects);
        // `-filetype=obj` 时每个函数是一个 `func.func`
        dialects.add(FuncDialect::all());
        Ok(Self { machine, dialects, ns: machine.ns(), comment: machine.comment() })
    }

    /// 去掉行注释（汇编里 `//` 或 `#` 之后；字符串内的不算）
    fn strip<'s>(&self, line: &'s str) -> &'s str {
        let mut in_str = false;
        let b = line.as_bytes();
        for i in 0..b.len() {
            match b[i] {
                b'"' => in_str = !in_str,
                _ if !in_str && line[i..].starts_with(self.comment) => return &line[..i],
                // aarch64 的 `;` 也是注释（同 llvm-mc 的 Darwin 风格），其余架构里 `;` 分隔语句，这里不拆
                b';' if !in_str && self.ns == "aarch64" => return &line[..i],
                _ => {}
            }
        }
        line
    }

    /// 编码的字节，llvm-mc 的写法：`[0x20,0x40,0x00,0x91]`
    fn bytes(b: &[u8]) -> String {
        let parts: Vec<String> = b.iter().map(|x| format!("0x{x:02x}")).collect();
        format!("[{}]", parts.join(","))
    }

    /// 汇编一条语句：输出打印回的汇编（可能多行）与编码
    fn assemble(&self, ctx: &Context, stmt: &str, show: bool, out: &mut String) -> Result<(), (usize, String)> {
        let mut cfg = ControlFlowGraph::new(ctx);
        let mut ssa = StaticSingleAssignment::new(&mut cfg);
        let r = ssa.create_region();
        self.dialects.parse_asm(self.ns, ctx, &mut ssa, r, stmt).map_err(|e| (e.offset(), e.message().to_string()))?;
        let asm = self.dialects.print_asm(ctx, &ssa, r).map_err(|e| (0, e.to_string()))?;
        if !show {
            for l in asm.lines() {
                out.push_str(&format!("\t{}\n", l.trim()));
            }
            return Ok(());
        }
        let mc = self.dialects.print_mc(ctx, &ssa, r, 0, 0).map_err(|e| (0, e.to_string()))?;
        let (bytes, fixups) = mc.into_parts();
        let text: Vec<&str> = asm.lines().map(str::trim).filter(|l| !l.is_empty()).collect();
        out.push_str(&format!("\t{:<40}{} encoding: {}\n", text.join("; "), self.comment, Self::bytes(&bytes)));
        for f in &fixups {
            let target = match &f.target {
                Target::Symbol(s) => s.to_string(),
                t => format!("{t:?}"),
            };
            out.push_str(&format!("\t{:<40}{} fixup A - offset: {}, value: {target}, kind: {}\n", "", self.comment, f.at, f.kind.0));
        }
        Ok(())
    }

    /// 反汇编一行字节；`show` 时附上这行的编码（同 llvm-mc 的 `--disassemble --show-encoding`）
    fn disassemble(&self, ctx: &Context, bytes: &[u8], show: bool, out: &mut String) -> Result<(), (usize, String)> {
        let mut cfg = ControlFlowGraph::new(ctx);
        let mut ssa = StaticSingleAssignment::new(&mut cfg);
        let r = ssa.create_region();
        self.dialects.parse_mc(self.ns, ctx, &mut ssa, r, bytes).map_err(|e| (e.offset(), e.message().to_string()))?;
        let asm = self.dialects.print_asm(ctx, &ssa, r).map_err(|e| (0, e.to_string()))?;
        let text: Vec<&str> = asm.lines().map(str::trim).filter(|l| !l.is_empty()).collect();
        if show {
            out.push_str(&format!("\t{:<40}{} encoding: {}\n", text.join("; "), self.comment, Self::bytes(bytes)));
        } else {
            for l in text {
                out.push_str(&format!("\t{l}\n"));
            }
        }
        Ok(())
    }
}

/// 一行文本形式的字节：`0x20 0x40`、`[0x20,0x40]`、十进制亦可
fn parse_bytes(s: &str) -> Result<Vec<u8>, String> {
    s.split(|c: char| c.is_whitespace() || c == ',' || c == '[' || c == ']')
        .filter(|w| !w.is_empty())
        .map(|w| {
            let v = match w.strip_prefix("0x").or_else(|| w.strip_prefix("0X")) {
                Some(h) => u8::from_str_radix(h, 16),
                None => w.parse(),
            };
            v.map_err(|_| format!("`{w}` 不是字节"))
        })
        .collect()
}

fn run(cli: &Cli) -> Result<bool, String> {
    let src = if cli.input == "-" {
        let mut s = String::new();
        io::stdin().read_to_string(&mut s).map_err(|e| format!("读 stdin：{e}"))?;
        s
    } else {
        fs::read_to_string(&cli.input).map_err(|e| format!("读 {}：{e}", cli.input))?
    };
    let name = if cli.input == "-" { "<stdin>" } else { cli.input.as_str() };
    let arch = Arch::new(&cli.triple, &cli.mattr, cli.target_abi.as_deref())?;
    let mut ctx = Context::new();
    arch.dialects.declare(&mut ctx);
    if cli.filetype == "obj" {
        if cli.disassemble {
            return Err("-filetype=obj 不能与 --disassemble 同用".to_string());
        }
        let exec = MultiThreadExecutor::default();
        // aarch64 的 `;` 也是注释（同 llvm-mc 的 Darwin 风格）
        let comments = if arch.ns == "aarch64" { &[arch.comment, ";"][..] } else { &[arch.comment] };
        let mut cfg = arch.dialects.parse_asm_file((&exec, &ctx), arch.ns, comments, &src).map_err(|e| format!("{name}:{}: {}", src[..e.offset().min(src.len())].matches('\n').count() + 1, e.message()))?;
        let ssa = StaticSingleAssignment::new(&mut cfg);
        let mut obj = Memory::new();
        ElfObject::new(arch.machine.writer(), &ObjectBuilder::new(), Module::new(&arch.dialects, &ctx, &ssa, ssa.cfg().top()))
            .emit(&mut obj, &exec)
            .map_err(|e| format!("{name}: {e}"))?;
        write_out(&cli.output, obj.bytes())?;
        return Ok(true);
    }
    let mut out = String::new();
    let mut ok = true;
    for (i, raw) in src.lines().enumerate() {
        let line = arch.strip(raw);
        let stmt = line.trim();
        if stmt.is_empty() {
            continue;
        }
        let col0 = line.len() - line.trim_start().len();
        let res = if cli.disassemble {
            parse_bytes(stmt).map_err(|e| (0, e)).and_then(|b| arch.disassemble(&ctx, &b, cli.show_encoding, &mut out))
        } else if stmt.ends_with(':') && !stmt.contains(char::is_whitespace) {
            out.push_str(stmt);
            out.push('\n');
            Ok(())
        } else if stmt.starts_with('.') {
            out.push_str(&format!("\t{stmt}\n"));
            Ok(())
        } else {
            arch.assemble(&ctx, stmt, cli.show_encoding, &mut out)
        };
        if let Err((off, msg)) = res {
            ok = false;
            eprintln!("{name}:{}:{}: error: {msg}\n{raw}", i + 1, col0 + off + 1);
        }
    }
    write_out(&cli.output, out.as_bytes())?;
    Ok(ok)
}

/// 写到 `-o` 给的文件（`-` 为 stdout）
fn write_out(output: &str, bytes: &[u8]) -> Result<(), String> {
    let w: Box<dyn Write> = if output == "-" { Box::new(io::stdout()) } else { Box::new(fs::File::create(output).map_err(|e| format!("写 {output}：{e}"))?) };
    let mut w = io::BufWriter::new(w);
    w.write_all(bytes).and_then(|()| w.flush()).map_err(|e| format!("写出：{e}"))
}

/// 同 llvm-mc：单横线的长选项（`-triple`、`-filetype=obj`）当双横线的认
fn llvm_style_args(args: impl Iterator<Item = std::ffi::OsString>) -> Vec<std::ffi::OsString> {
    args.map(|a| match a.to_str() {
        Some(s) if s.len() > 2 && s.starts_with('-') && !s.starts_with("--") && s.as_bytes()[1].is_ascii_alphabetic() && s.as_bytes()[2] != b'=' => format!("-{s}").into(),
        _ => a,
    })
    .collect()
}

fn main() -> ExitCode {
    let cli = Cli::parse_from(llvm_style_args(std::env::args_os()));
    match run(&cli) {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(e) => {
            eprintln!("uno-mc: error: {e}");
            ExitCode::FAILURE
        }
    }
}
