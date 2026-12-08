//! `uno-mc`：对应 llvm-mc（机器码层的汇编 / 反汇编）。
//!
//! - 缺省：读汇编，逐条读进方言 op 再打印回汇编；`--show-encoding` 时每条后面附上编码（同 llvm-mc 的 `// encoding: [..]`），
//!   指向符号的 fixup 另起一行注明。
//! - `--disassemble`：读文本形式的字节（`0x20 0x40 0x00 0x91`、`[0x20,0x40,..]`，每行一段），反汇编成汇编。
//! - 标签行原样输出，伪指令（`.` 开头）暂不处理、原样输出。出错报到 stderr（`文件:行:列: error: ..`）后继续下一条，最后退出码为 1。
//!
//! 架构由 `--triple` 选（aarch64、riscv64 / riscv32、x86_64、i386 / i686）。

use std::fs;
use std::io::{self, Read, Write};
use std::process::ExitCode;

use clap::{ArgAction, Parser};
use mliruno::context::Context;
use mliruno::format::dialects::aarch64::Aarch64;
use mliruno::format::dialects::riscv::Riscv;
use mliruno::format::dialects::x86::{Bits16, Bits32, Bits64, X86};
use mliruno::format::{Dialects, SsaCfg, Target};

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

/// 一种架构：方言、命名空间、注释符
struct Arch {
    dialects: Dialects,
    ns: &'static str,
    comment: &'static str,
}

impl Arch {
    fn new(triple: &str, mattr: &[String]) -> Result<Self, String> {
        let arch = triple.split('-').next().unwrap_or("");
        let has = |f: &str| mattr.iter().any(|a| a == &format!("+{f}"));
        let mut d = Dialects::new();
        let (ns, comment) = match arch {
            "aarch64" | "arm64" => {
                d.add(Aarch64::default());
                ("aarch64", "//")
            }
            "riscv64" | "riscv32" => {
                // RV32 是另一套注册（不含 RV64 独有的 op，扩展用 *_rv32 的注册函数）
                let rv32 = arch == "riscv32";
                let mut rv = if rv32 { Riscv::rv32() } else { Riscv::default() };
                if has("c") {
                    if rv32 { rv.register_c_rv32() } else { rv.register_c() };
                }
                if has("zba") {
                    if rv32 { rv.register_zba_rv32() } else { rv.register_zba() };
                }
                if has("zbb") {
                    if rv32 { rv.register_zbb_rv32() } else { rv.register_zbb() };
                }
                if has("zbs") {
                    if rv32 { rv.register_zbs_rv32() } else { rv.register_zbs() };
                }
                if has("zicond") {
                    rv.register_zicond();
                }
                if has("zfh") {
                    if rv32 { rv.register_zfh_rv32() } else { rv.register_zfh() };
                }
                if has("q") {
                    if rv32 { rv.register_q_rv32() } else { rv.register_q() };
                }
                if has("zfa") {
                    if rv32 { rv.register_zfa_rv32() } else { rv.register_zfa() };
                    if has("zfh") {
                        rv.register_zfa_h();
                    }
                    if has("q") {
                        if rv32 { rv.register_zfa_q_rv32() } else { rv.register_zfa_q() };
                    }
                }
                d.add(rv);
                ("riscv", "#")
            }
            "x86_64" | "x86-64" => {
                d.add(X86::<Bits64>::default());
                ("x86", "#")
            }
            "i386" | "i486" | "i586" | "i686" => {
                if triple.ends_with("code16") {
                    d.add(X86::<Bits16>::default());
                } else {
                    d.add(X86::<Bits32>::default());
                }
                ("x86", "#")
            }
            _ => return Err(format!("不支持的三元组 `{triple}`")),
        };
        Ok(Self { dialects: d, ns, comment })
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
        let mut ssa = SsaCfg::new();
        let r = ssa.create_region();
        self.dialects.parse_asm(self.ns, ctx, &mut ssa, r, stmt).map_err(|e| (e.offset(), e.message().to_string()))?;
        let asm = self.dialects.print_asm(ctx, &ssa, r).map_err(|e| (0, e.to_string()))?;
        if !show {
            for l in asm.lines() {
                out.push_str(&format!("\t{}\n", l.trim()));
            }
            return Ok(());
        }
        let mc = self.dialects.print_mc(ctx, &ssa, r).map_err(|e| (0, e.to_string()))?;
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
        let mut ssa = SsaCfg::new();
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
    let arch = Arch::new(&cli.triple, &cli.mattr)?;
    let ctx = Context::new();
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
    let w: Box<dyn Write> = if cli.output == "-" { Box::new(io::stdout()) } else { Box::new(fs::File::create(&cli.output).map_err(|e| format!("写 {}：{e}", cli.output))?) };
    let mut w = io::BufWriter::new(w);
    w.write_all(out.as_bytes()).map_err(|e| format!("写出：{e}"))?;
    Ok(ok)
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    match run(&cli) {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(e) => {
            eprintln!("uno-mc: error: {e}");
            ExitCode::FAILURE
        }
    }
}
