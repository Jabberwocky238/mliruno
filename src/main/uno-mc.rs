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

use std::collections::HashSet;
use std::fs;
use std::io::{self, Read, Write};
use std::process::ExitCode;

use clap::{ArgAction, Parser};
use functable::{Executor, MultiThreadExecutor};
use mliruno::context::{At, Context, ControlFlowGraph, Fork, StaticSingleAssignment};
use mliruno::format::dialects::func::{FuncDialect, FuncOp};
use mliruno::format::{Dialects, Target};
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

    /// 读整个汇编文件：不以 `.L` 开头的标签开始一个函数，各成一个 `func.func`（`.globl` 的公开，其余 private）；只认代码段的伪指令。
    /// 函数之间互不相干，按 `exec` 分批并行读。报次序上第一个错：（在文件里的偏移, 原因）
    fn read_asm(&self, (exec, ctx): (&impl Executor, &Context), src: &str) -> Result<ControlFlowGraph, (usize, String)> {
        // 伪指令去掉开头的 `.`；`.L` 一类标签不是
        let directive = |line: &str| line.trim_start().starts_with('.') && !self.strip(line).trim_end().ends_with(':');
        // 各函数：名字、函数体的起止
        let mut funcs: Vec<(&str, usize, usize)> = Vec::new();
        let mut globals: HashSet<&str> = HashSet::new();
        let mut next = 0;
        for raw in src.split_inclusive('\n') {
            let at = next;
            next += raw.len();
            // 函数里的普通指令占绝大多数，不必细看
            if !funcs.is_empty() && !raw.contains(':') && !raw.trim_start().starts_with('.') {
                continue;
            }
            let line = self.strip(raw).trim();
            if directive(raw) {
                let (name, arg) = line[1..].split_once(char::is_whitespace).unwrap_or((&line[1..], ""));
                match name {
                    "globl" | "global" => globals.extend(arg.split(',').map(str::trim)),
                    "text" | "type" | "size" | "p2align" | "align" | "balign" | "file" | "ident" | "option" | "attribute" | "cfi_startproc" | "cfi_endproc" | "addrsig" => {}
                    "section" if arg.trim_start().starts_with(".text") => {}
                    _ => return Err((at, format!("暂不支持伪指令 `.{name}`（数据请写成 .mlir 的 memref.global）"))),
                }
            } else if let Some(name) = line.strip_suffix(':').filter(|l| !l.starts_with(".L") && !l.contains(char::is_whitespace)) {
                if let Some(f) = funcs.last_mut() {
                    f.2 = at;
                }
                funcs.push((name, next, src.len()));
            } else if !line.is_empty() && funcs.is_empty() {
                return Err((at, "指令不在任何函数（标签）之下".to_string()));
            }
        }
        // 分成字数差不多的几批，各批读进自己的 fork，再按次序并回来
        let mut cfg = ControlFlowGraph::new(ctx);
        let share = src.len() / (exec.threads() * 4) + 1;
        let batches: Vec<_> = funcs.chunk_by(|a, b| a.1 / share == b.1 / share).collect();
        let mut forks: Vec<_> = batches.iter().map(|_| (cfg.fork(), Ok(()))).collect();
        let read = |cfg: &mut ControlFlowGraph, &(name, from, to): &(&str, usize, usize)| {
            let mut ssa = StaticSingleAssignment::new(cfg);
            let func = FuncOp { sym_name: name.to_string(), sym_visibility: (!globals.contains(name)).then(|| "private".to_string()), ..FuncOp::default() };
            let at = At::End(ssa.cfg().top());
            let op = self.dialects.create_op(&mut ssa, &func, at);
            let region = ssa.op(op).regions()[0];
            // 注释、伪指令换成一样长的空白，报错的位置仍是文件里的
            let mut body = String::with_capacity(to - from);
            for raw in src[from..to].split_inclusive('\n') {
                let keep = if directive(raw) { 0 } else { self.strip(raw).len() };
                body.push_str(&raw[..keep]);
                body.extend(raw[keep..].bytes().map(|b| if b == b'\n' { '\n' } else { ' ' }));
            }
            self.dialects.parse_asm(self.ns, ctx, &mut ssa, region, &body).map(drop).map_err(|e| (from + e.offset(), format!("函数 {name}：{}", e.message())))
        };
        exec.scope(|s| {
            for (funcs, (fork, ran)) in batches.into_iter().zip(&mut forks) {
                let read = &read;
                s.execute(move || *ran = funcs.iter().try_for_each(|f| read(fork, f)), None);
            }
        });
        let top = cfg.top();
        for (fork, ran) in forks {
            ran?;
            cfg.absorb(exec, fork, top);
        }
        Ok(cfg)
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
        let mut cfg = arch.read_asm((&exec, &ctx), &src).map_err(|(at, why)| format!("{name}:{}: {why}", src[..at.min(src.len())].matches('\n').count() + 1))?;
        let ssa = StaticSingleAssignment::new(&mut cfg);
        let mut obj = Memory::new();
        ElfObject::new(arch.machine.writer(), &ObjectBuilder::new(), Module::new(&arch.dialects, &ctx, &ssa, ssa.cfg().top()))
            .emit(&exec, &mut obj)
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

#[cfg(all(test, feature = "dialect-aarch64"))]
mod tests {
    use core::num::NonZeroUsize;

    use super::*;

    /// 并行读入：函数的次序、可见性、内容与单线程相同；报最靠前的错，位置是文件里的
    #[test]
    fn reads_whole_file() {
        let arch = Arch::new("aarch64", &[], None).unwrap();
        let mut ctx = Context::new();
        arch.dialects.declare(&mut ctx);
        let (many, one) = (MultiThreadExecutor::default(), MultiThreadExecutor::from(NonZeroUsize::MIN));
        let mut src = String::from("\t.text\n\t.globl f0, f7 // 公开\n");
        for i in 0..200 {
            src += &format!("f{i}: // 函数\n\t.cfi_startproc\n\tnop\n.L{i}: ; 环\n\tadd x0, x0, #{i} // 注释: 有冒号\n\tcbnz x0, .L{i} ; 又一种\n\tbl f{}\n\tret\n\t.cfi_endproc\n", (i + 1) % 200);
        }
        let show = |exec: &MultiThreadExecutor| {
            let mut cfg = arch.read_asm((exec, &ctx), &src).unwrap();
            let ssa = StaticSingleAssignment::new(&mut cfg);
            let funcs: Vec<_> = ssa.block(ssa.cfg().top()).ops().map(|o| (ssa.op(o).get::<FuncOp>().unwrap(), ssa.op(o).regions()[0])).collect();
            funcs.into_iter().map(|(f, r)| (f.sym_name, f.sym_visibility, arch.dialects.print_asm(&ctx, &ssa, r).unwrap())).collect::<Vec<_>>()
        };
        let got = show(&many);
        assert_eq!(got, show(&one));
        assert!(got.len() == 200 && got.iter().enumerate().all(|(i, f)| f.0 == format!("f{i}") && f.1.is_none() == matches!(i, 0 | 7) && f.2.contains(&format!("#{i}\n"))));

        let line = |text: &str, at: usize| text[..at].matches('\n').count();
        // 两处错都在函数里，报前一处
        let bad = src.replace("x0, #150 ", "x0, #x ").replace("x0, #60 ", "q9, #60 ");
        for exec in [&many, &one] {
            let (at, why) = arch.read_asm((exec, &ctx), &bad).err().unwrap();
            assert!(why.starts_with("函数 f60：") && line(&bad, at) == line(&bad, bad.find("q9, #60").unwrap()), "{at} {why}");
        }
        for (bad, want) in [("\tret\n", 0), ("f:\n\tret\n\t.quad 1\n", 2)] {
            let (at, why) = arch.read_asm((&one, &ctx), bad).err().unwrap();
            assert_eq!(line(bad, at), want, "{why}");
        }
    }
}
