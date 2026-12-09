//! `ulang`：对标 clang 的编译器驱动。按输入文件的扩展名决定从哪一步开始，按 `-c` / `-S` 决定停在哪一步：
//!
//! | 输入 | 处理 |
//! | --- | --- |
//! | `.rs` | rustc 做前端、mliruno 的 rustc 后端（`exts/rustc_codegen_mliruno`）把 MIR 翻成 llvm 方言；再 mem2reg、规范化、CSE、选指令（riscv32、riscv64、aarch64）、寄存器分配 |
//! | `.mlir` | 读入 IR：已是目标方言（`func.func` 里是机器指令、`memref.global` 是数据）的直接用；riscv32 / riscv64 上含 arith / index / cf / scf / func / memref 的先 scf→cf、直接选指令（`ArithToRiscv`）、寄存器分配；含 `llvm.func` 的同 `.rs` 走 llvm 方言选指令 |
//! | `.s` | 汇编：非 `.L` 开头的标签开始一个函数，`.globl` 标出全局符号 |
//! | `.o` / `.a` | 只参与链接 |
//!
//! 缺省链接成静态可执行文件（mlirtarget 自带的 `Linker`，不调外部链接器，也不自动加 crt / libc：
//! 需要时把 `crt1.o`、`libc.a` 等作为输入或用 `-l` 给出）。`-c` 只生成目标文件，`-S` 只生成汇编。
//!
//! `.rs` 按 `--crate-type=lib`、`-Cpanic=abort`、`-Ccodegen-units=1`（一个 `.rs` 一个目标文件）编译；rustc 用 `rustc +nightly`（`ULANG_RUSTC` 可换），
//! 后端 dylib 依次找 `ULANG_RUSTC_BACKEND`、ulang 所在目录、仓库里 `exts/rustc_codegen_mliruno/target/{release,debug}`。
//!
//! 选项照 clang：`-o`、`-c`、`-S`、`-target <三元组>` / `--target=<三元组>`、`-march=`（RISC-V 扩展）、
//! `-L<目录>`、`-l<名字>`、`-e <入口>`、`-T <链接脚本>`、`-nostdlib`（总是如此，接受后忽略）、`-O<n>`（接受后忽略）、
//! `-fno-integrated-as` 等未知的 `-f*` / `-W*` 忽略。

use std::fs;
use std::io::Cursor;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use mliruno::context::{Context, Op};
use mliruno::format::dialects::aarch64::Aarch64 as Aarch64Isa;
use mliruno::format::dialects::builtin::BuiltinDialect;
use mliruno::format::dialects::llvm::LlvmDialect;
use mliruno::format::dialects::arith::ArithDialect;
use mliruno::format::dialects::cf::CfDialect;
use mliruno::format::dialects::func::{FuncDialect, FuncOp};
use mliruno::format::dialects::index::IndexDialect;
use mliruno::format::dialects::memref::MemrefDialect;
use mliruno::format::dialects::scf::ScfDialect;
use mliruno::format::dialects::riscv::{Riscv as RiscvIsa, Rv32, Rv64, Xlen};
use mliruno::format::dialects::x86::{Bits64, X86};
use mliruno::format::{At, Dialects, Exec, SsaCfg};
use mliruno::moremath::ThreadMulti;
use mliruno::pass::{Aarch64RegAlloc, ArithToRiscv, Canonicalize, CommonSubexpressionElimination, LlvmToAarch64, LlvmToRiscv, Mem2Reg, PassCx, PassManager, RiscvFloatAbi, RiscvRegAlloc, ScfToCf};
use mliruno::target::{Aarch64, ElfArch, ElfWriter, I386, Layout, Linker, Object, ObjectBuilder, Riscv, X86_64};

const HELP: &str = "\
用法：ulang [选项] 文件...

  -c                 只编译 / 汇编，生成 .o
  -S                 只生成汇编 .s
  -emit-llvm         与 -S 同用：.rs 只生成 llvm 方言 IR（.ll）
  -o <文件>          输出文件（缺省：a.out / <输入>.o / <输入>.s）
  -target <三元组>   目标：aarch64、riscv64、riscv32、x86_64、i386（也写 --target=..）
  -march=<isa>       RISC-V 扩展，如 rv64gc、rv64imac_zba_zbb
  -mabi=<abi>        RISC-V 调用约定：ilp32、ilp32f、ilp32d、lp64、lp64f、lp64d（缺省按 -march 的 F / D）
  -L<目录>           库搜索目录
  -l<名字>           链接 lib<名字>.a
  -e <符号>          入口符号（缺省：链接脚本的 ENTRY，再缺省 _start）
  -mconst-pool=gp,tp RISC-V：两条指令以上的常量放进模块级常量池，经这些基址寄存器取（宿主不得另用它们）
  -mfpr-spill        RISC-V：整数溢出槽放进函数没用到的浮点寄存器
  -T <脚本>          链接脚本（GNU ld / lld 的子集：ENTRY、SECTIONS、`.`、ALIGN、/DISCARD/、赋值、PROVIDE）
  -nostdlib          （总是如此）
  -O<n>              .rs 交给 rustc -O；其余暂不起作用
  --help             显示帮助

输入：.rs（Rust）、.mlir（目标方言 IR）、.s（汇编）、.o、.a";

/// 停在哪一步
#[derive(Clone, Copy, PartialEq, Eq)]
enum Stop {
    Asm,
    Object,
    Link,
}

/// 命令行
struct Options {
    stop: Stop,
    output: Option<String>,
    triple: String,
    march: Option<String>,
    mabi: Option<String>,
    lib_dirs: Vec<PathBuf>,
    /// 输入：文件，或 `-l` 给出的库名（保持命令行顺序）
    inputs: Vec<Input>,
    entry: Option<String>,
    /// `-T`
    script: Option<PathBuf>,
    /// `-mconst-pool=`：常量池的基址寄存器编号
    pool: Vec<u8>,
    /// `-mfpr-spill`
    fpr_spill: bool,
    /// `-emit-llvm`
    emit_llvm: bool,
    /// `-O<n>`，n > 0
    optimize: bool,
}

enum Input {
    File(PathBuf),
    Lib(String),
}

impl Options {
    fn parse(args: &[String]) -> Result<Option<Self>, String> {
        let mut o = Options {
            stop: Stop::Link,
            output: None,
            triple: "aarch64".to_string(),
            march: None,
            mabi: None,
            lib_dirs: Vec::new(),
            inputs: Vec::new(),
            entry: None,
            script: None,
            pool: Vec::new(),
            fpr_spill: false,
            emit_llvm: false,
            optimize: false,
        };
        let mut it = args.iter();
        let value = |it: &mut std::slice::Iter<'_, String>, opt: &str| it.next().cloned().ok_or_else(|| format!("{opt} 缺少参数"));
        while let Some(a) = it.next() {
            match a.as_str() {
                "--help" | "-help" => return Ok(None),
                "-c" => o.stop = Stop::Object,
                "-S" => o.stop = Stop::Asm,
                "-emit-llvm" => o.emit_llvm = true,
                "-o" => o.output = Some(value(&mut it, "-o")?),
                "-target" | "--target" => o.triple = value(&mut it, "-target")?,
                "-e" => o.entry = Some(value(&mut it, "-e")?),
                "-T" => o.script = Some(value(&mut it, "-T")?.into()),
                "-L" => o.lib_dirs.push(value(&mut it, "-L")?.into()),
                "-l" => o.inputs.push(Input::Lib(value(&mut it, "-l")?)),
                "-nostdlib" | "-static" | "-ffreestanding" | "-g" | "-v" => {}
                _ if a.starts_with("--target=") => o.triple = a["--target=".len()..].to_string(),
                _ if a.starts_with("-march=") => o.march = Some(a["-march=".len()..].to_string()),
                _ if a.starts_with("-mabi=") => o.mabi = Some(a["-mabi=".len()..].to_string()),
                "-mfpr-spill" => o.fpr_spill = true,
                _ if a.starts_with("-mconst-pool=") => {
                    for r in a["-mconst-pool=".len()..].split(',') {
                        o.pool.push(match r {
                            "gp" | "x3" => 3,
                            "tp" | "x4" => 4,
                            _ => return Err(format!("-mconst-pool 只能用 gp、tp：{r}")),
                        });
                    }
                }
                _ if a.starts_with("-o") && a.len() > 2 => o.output = Some(a[2..].to_string()),
                _ if a.starts_with("-L") => o.lib_dirs.push(a[2..].into()),
                _ if a.starts_with("-T") && a.len() > 2 => o.script = Some(a[2..].into()),
                _ if a.starts_with("-l") => o.inputs.push(Input::Lib(a[2..].to_string())),
                _ if a.starts_with("-O") => o.optimize = a != "-O0",
                _ if a.starts_with("-f") || a.starts_with("-W") || a.starts_with("-m") || a.starts_with("-std=") => {}
                _ if a.starts_with('-') && a.len() > 1 => return Err(format!("不认识的选项 `{a}`")),
                _ => o.inputs.push(Input::File(a.into())),
            }
        }
        if o.inputs.is_empty() {
            return Err("没有输入文件".to_string());
        }
        Ok(Some(o))
    }
}

/// 目标架构：方言（汇编 / IR 用）与目标文件、链接的参数
#[derive(Clone, Copy)]
enum Arch {
    Aarch64,
    X86_64,
    I386,
    /// `fpu`：`-march` 里的硬件浮点（没有的浮点类型走软件浮点）
    Riscv64 { flags: u32, fpu: RiscvFloatAbi },
    Riscv32 { flags: u32, fpu: RiscvFloatAbi },
}

impl Arch {
    fn new(triple: &str, march: Option<&str>, mabi: Option<&str>) -> Result<Self, String> {
        let arch = triple.split('-').next().unwrap_or("");
        let abi = match mabi.map(|a| a.trim_start_matches("ilp32").trim_start_matches("lp64")) {
            None => None,
            Some("") => Some(0),
            Some("f") => Some(Riscv::FLOAT_ABI_SINGLE),
            Some("d") => Some(Riscv::FLOAT_ABI_DOUBLE),
            Some(_) => return Err(format!("不认识的 -mabi={}", mabi.unwrap_or(""))),
        };
        let rv_flags = |m: Option<&str>| {
            let ext = Riscv64Ext::parse(m.unwrap_or("rv64gc"));
            let mut f = 0;
            if ext.c {
                f |= Riscv::RVC;
            }
            f |= match abi {
                Some(a) => a,
                None if ext.d => Riscv::FLOAT_ABI_DOUBLE,
                None if ext.f => Riscv::FLOAT_ABI_SINGLE,
                None => 0,
            };
            f
        };
        Ok(match arch {
            "aarch64" | "arm64" => Arch::Aarch64,
            "x86_64" | "x86-64" | "amd64" => Arch::X86_64,
            "i386" | "i486" | "i586" | "i686" | "x86" => Arch::I386,
            "riscv64" => Arch::Riscv64 { flags: rv_flags(march), fpu: fpu(march.unwrap_or("rv64gc")) },
            "riscv32" => Arch::Riscv32 { flags: rv_flags(march.or(Some("rv32gc"))), fpu: fpu(march.unwrap_or("rv32gc")) },
            _ => return Err(format!("不支持的目标 `{triple}`")),
        })
    }

    /// 汇编 / 机器指令所在的方言命名空间；没有的架构只能链接
    fn ns(self) -> Option<&'static str> {
        match self {
            Arch::Aarch64 => Some("aarch64"),
            Arch::X86_64 => Some("x86"),
            Arch::I386 => None,
            Arch::Riscv64 { .. } | Arch::Riscv32 { .. } => Some("riscv"),
        }
    }

    /// 读写这个架构要用的方言：机器指令方言 + func、memref，`.rs` 经过的 builtin、llvm，`.mlir` 可带的 arith、index、cf、scf
    fn dialects(self, march: Option<&str>) -> Dialects {
        let mut d = Dialects::new();
        match self {
            Arch::Aarch64 => d.add(Aarch64Isa::default()),
            Arch::X86_64 => d.add(X86::<Bits64>::default()),
            Arch::I386 => {}
            Arch::Riscv64 { .. } | Arch::Riscv32 { .. } => {
                let rv32 = matches!(self, Arch::Riscv32 { .. });
                let ext = Riscv64Ext::parse(march.unwrap_or(if rv32 { "rv32gc" } else { "rv64gc" }));
                if rv32 {
                    d.add(ext.dialect::<Rv32>());
                } else {
                    d.add(ext.dialect::<Rv64>());
                }
            }
        }
        d.add(FuncDialect::all());
        d.add(MemrefDialect::all());
        d.add(ArithDialect::all());
        d.add(IndexDialect::all());
        d.add(CfDialect::all());
        d.add(ScfDialect::all());
        d.add(BuiltinDialect::all());
        d.add(LlvmDialect::all());
        d
    }

    fn layout(self) -> Layout {
        match self {
            Arch::Aarch64 => Aarch64::new().layout(),
            Arch::X86_64 => X86_64.layout(),
            Arch::I386 => I386.layout(),
            Arch::Riscv64 { flags, .. } => Riscv::rv64(flags).layout(),
            Arch::Riscv32 { flags, .. } => Riscv::rv32(flags).layout(),
        }
    }

    fn writer(self) -> ElfWriter {
        match self {
            Arch::Aarch64 => ElfWriter::new(Aarch64::new()),
            Arch::X86_64 => ElfWriter::new(X86_64),
            Arch::I386 => ElfWriter::new(I386),
            Arch::Riscv64 { flags, .. } => ElfWriter::new(Riscv::rv64(flags)),
            Arch::Riscv32 { flags, .. } => ElfWriter::new(Riscv::rv32(flags)),
        }
    }

    fn linker(self) -> Linker {
        match self {
            Arch::Aarch64 => Linker::new(Aarch64::new()),
            Arch::X86_64 => Linker::new(X86_64),
            Arch::I386 => Linker::new(I386),
            Arch::Riscv64 { flags, .. } => Linker::new(Riscv::rv64(flags)),
            Arch::Riscv32 { flags, .. } => Linker::new(Riscv::rv32(flags)),
        }
    }
}

/// `-march` 里的硬件浮点：有 D 为 `Double`、只有 F 为 `Single`、都没有为 `Soft`
fn fpu(march: &str) -> RiscvFloatAbi {
    let ext = Riscv64Ext::parse(march);
    match (ext.f, ext.d) {
        (_, true) => RiscvFloatAbi::Double,
        (true, false) => RiscvFloatAbi::Single,
        _ => RiscvFloatAbi::Soft,
    }
}

/// ELF 标志里的浮点调用约定
fn float_abi(flags: u32) -> RiscvFloatAbi {
    if flags & Riscv::FLOAT_ABI_DOUBLE == Riscv::FLOAT_ABI_DOUBLE {
        RiscvFloatAbi::Double
    } else if flags & Riscv::FLOAT_ABI_SINGLE != 0 {
        RiscvFloatAbi::Single
    } else {
        RiscvFloatAbi::Soft
    }
}

/// `-march=` 里与注册有关的 RISC-V 扩展
#[derive(Default)]
struct Riscv64Ext {
    c: bool,
    f: bool,
    d: bool,
    q: bool,
    zba: bool,
    zbb: bool,
    zbs: bool,
    zicond: bool,
    zfh: bool,
    zfa: bool,
}

impl Riscv64Ext {
    /// `rv64gc`、`rv64imafdc_zba_zbb` 等；`g` = `imafd`
    fn parse(march: &str) -> Self {
        let mut e = Riscv64Ext::default();
        let rest = march.trim_start_matches("rv64").trim_start_matches("rv32");
        let mut parts = rest.split('_');
        for ch in parts.next().unwrap_or("").chars() {
            match ch {
                'g' => {
                    e.f = true;
                    e.d = true;
                }
                'c' => e.c = true,
                'f' => e.f = true,
                'd' => e.d = true,
                'q' => e.q = true,
                'b' => {
                    e.zba = true;
                    e.zbb = true;
                    e.zbs = true;
                }
                _ => {}
            }
        }
        for z in parts {
            match z {
                "zba" => e.zba = true,
                "zbb" => e.zbb = true,
                "zbs" => e.zbs = true,
                "zicond" => e.zicond = true,
                "zfh" => e.zfh = true,
                "zfa" => e.zfa = true,
                _ => {}
            }
        }
        e
    }

    /// 按扩展注册的 riscv 方言（扩展启用 = 注册它的 op）
    fn dialect<X: Xlen>(&self) -> RiscvIsa<X> {
        let mut rv = RiscvIsa::<X>::default();
        if self.c {
            rv.register_c();
        }
        if self.zba {
            rv.register_zba();
        }
        if self.zbb {
            rv.register_zbb();
        }
        if self.zbs {
            rv.register_zbs();
        }
        if self.zicond {
            rv.register_zicond();
        }
        if self.zfh {
            rv.register_zfh();
        }
        if self.q {
            rv.register_q();
        }
        if self.zfa {
            rv.register_zfa();
            if self.zfh {
                rv.register_zfa_h();
            }
            if self.q {
                rv.register_zfa_q();
            }
        }
        rv
    }
}

/// 一次编译用到的环境
struct Driver<'d> {
    arch: Arch,
    /// RISC-V 寄存器分配的选项：常量池的基址寄存器、整数溢出进浮点寄存器
    pool: Vec<u8>,
    fpr_spill: bool,
    dialects: &'d Dialects,
    ctx: &'d Context,
    exec: &'d dyn Exec,
}

/// 汇编源码里的一个函数：名字、是否全局、函数体
struct AsmFunc<'s> {
    name: &'s str,
    global: bool,
    body: String,
}

impl<'d> Driver<'d> {
    fn ns(&self, path: &Path) -> Result<&'static str, String> {
        self.arch.ns().ok_or_else(|| format!("{}: 目标没有汇编 / 机器指令方言，只能链接 .o / .a", path.display()))
    }

    /// 拆汇编：去注释、处理伪指令，非 `.L` 开头的标签开始一个函数
    fn split_asm<'s>(&self, path: &Path, src: &'s str) -> Result<Vec<AsmFunc<'s>>, String> {
        let comment = if matches!(self.arch, Arch::Aarch64) { "//" } else { "#" };
        let mut globals: Vec<&str> = Vec::new();
        let mut funcs: Vec<AsmFunc<'s>> = Vec::new();
        for (no, raw) in src.lines().enumerate() {
            let line = raw.split(comment).next().unwrap_or("").trim();
            let line = if matches!(self.arch, Arch::Aarch64) { line.split(';').next().unwrap_or("").trim() } else { line };
            if line.is_empty() {
                continue;
            }
            let err = |m: &str| format!("{}:{}: {m}", path.display(), no + 1);
            if let Some(d) = line.strip_prefix('.')
                && !line.ends_with(':')
            {
                let (name, arg) = d.split_once(char::is_whitespace).unwrap_or((d, ""));
                match name {
                    "globl" | "global" => globals.extend(arg.split(',').map(str::trim)),
                    "text" | "type" | "size" | "p2align" | "align" | "balign" | "file" | "ident" | "option" | "attribute" | "cfi_startproc"
                    | "cfi_endproc" | "addrsig" => {}
                    "section" if arg.trim_start().starts_with(".text") => {}
                    _ => return Err(err(&format!("暂不支持伪指令 `.{name}`（数据请写成 .mlir 的 memref.global）"))),
                }
                continue;
            }
            if let Some(label) = line.strip_suffix(':')
                && !label.starts_with(".L")
                && !label.contains(char::is_whitespace)
            {
                funcs.push(AsmFunc { name: label, global: false, body: String::new() });
                continue;
            }
            let Some(f) = funcs.last_mut() else { return Err(err("指令不在任何函数（标签）之下")) };
            f.body.push_str(line);
            f.body.push('\n');
        }
        for f in &mut funcs {
            f.global = globals.contains(&f.name);
        }
        Ok(funcs)
    }

    /// 汇编源码 → SsaCfg（每个函数一个 `func.func`，函数体读进它的 region）
    fn asm_to_ir<'a>(&self, path: &Path, src: &str) -> Result<SsaCfg<'a>, String> {
        let ns = self.ns(path)?;
        let funcs = self.split_asm(path, src)?;
        let mut ssa = self.dialects.parse(self.ctx, "", self.exec).map_err(|e| format!("{}: {e}", path.display()))?;
        let top = ssa.top();
        for f in funcs {
            let func = FuncOp {
                sym_name: f.name.to_string(),
                sym_visibility: if f.global { None } else { Some("private".to_string()) },
                ..FuncOp::default()
            };
            let op = ssa.create("func.func", func.state());
            ssa.op_mut(op).insert(At::End(top));
            let r = ssa.op(op).region(0);
            self.dialects.parse_asm(ns, self.ctx, &mut ssa, r, &f.body).map_err(|e| format!("{}: 函数 {}: {e}", path.display(), f.name))?;
        }
        Ok(ssa)
    }

    /// 读入一个源文件（.mlir / .s；.rs 时 `src` 是 rustc 后端生成的 llvm 方言）成 IR
    fn load<'a>(&self, path: &Path, src: &'a str) -> Result<SsaCfg<'a>, String> {
        match ext(path) {
            "mlir" => {
                let mut ssa = self.dialects.parse(self.ctx, src, self.exec).map_err(|e| format!("{}: {e}", path.display()))?;
                if contains(&ssa, |n| n == "llvm.func") {
                    self.lower_llvm(path, &mut ssa)?;
                } else if contains(&ssa, high_level) {
                    self.lower_high(path, &mut ssa)?;
                }
                Ok(ssa)
            }
            "rs" => {
                let mut ssa = self.dialects.parse(self.ctx, src, self.exec).map_err(|e| format!("{}: {e}", path.display()))?;
                self.lower_llvm(path, &mut ssa)?;
                Ok(ssa)
            }
            "s" | "S" | "asm" => self.asm_to_ir(path, src),
            e => Err(format!("{}: 不认识的输入类型 `.{e}`", path.display())),
        }
    }

    /// 带上命令行选项的 RISC-V 寄存器分配
    fn riscv_regalloc(&self, r: RiscvRegAlloc) -> RiscvRegAlloc {
        r.const_pool(&self.pool).fpr_spill(self.fpr_spill)
    }

    /// llvm 方言 → 目标机器指令：mem2reg、规范化、CSE、选指令、寄存器分配；`module` 拆掉，内容放到顶层
    fn lower_llvm(&self, path: &Path, ssa: &mut SsaCfg<'_>) -> Result<(), String> {
        let err = |e: &dyn std::fmt::Display| format!("{}: {e}", path.display());
        let pm = PassManager::new().add(Mem2Reg::new()).add(Canonicalize::new()).add(CommonSubexpressionElimination::new());
        let pm = match self.arch {
            Arch::Riscv64 { flags, fpu } => pm.add(LlvmToRiscv::rv64_with(float_abi(flags)).fpu(fpu)).add(self.riscv_regalloc(RiscvRegAlloc::rv64())),
            Arch::Riscv32 { flags, fpu } => pm.add(LlvmToRiscv::rv32_with(float_abi(flags)).fpu(fpu)).add(self.riscv_regalloc(RiscvRegAlloc::rv32())),
            Arch::Aarch64 => pm.add(LlvmToAarch64::new()).add(Aarch64RegAlloc::new()),
            _ => return Err(err(&"llvm 方言目前只能下降到 riscv32、riscv64、aarch64")),
        };
        pm.run(PassCx::new(self.ctx, self.dialects), ssa, self.exec).map_err(|e| err(&e))?;
        flatten_modules(ssa);
        Ok(())
    }

    /// arith / index / cf / scf / func / memref → riscv 机器指令：scf→cf、直接选指令、寄存器分配；`module` 拆掉
    fn lower_high(&self, path: &Path, ssa: &mut SsaCfg<'_>) -> Result<(), String> {
        let err = |e: &dyn std::fmt::Display| format!("{}: {e}", path.display());
        let pm = PassManager::new().add(ScfToCf::new());
        let pm = match self.arch {
            Arch::Riscv64 { flags, .. } => pm.add(ArithToRiscv::rv64_with(float_abi(flags))).add(self.riscv_regalloc(RiscvRegAlloc::rv64())),
            Arch::Riscv32 { flags, .. } => pm.add(ArithToRiscv::rv32_with(float_abi(flags))).add(self.riscv_regalloc(RiscvRegAlloc::rv32())),
            _ => return Err(err(&"arith 等上游方言目前只能直接下降到 riscv32、riscv64")),
        };
        pm.run(PassCx::new(self.ctx, self.dialects), ssa, self.exec).map_err(|e| err(&e))?;
        flatten_modules(ssa);
        Ok(())
    }

    /// IR → 汇编文本（每个 `func.func` 一段，带 `.globl` 与标签）
    fn emit_asm(&self, path: &Path, ssa: &SsaCfg<'_>) -> Result<String, String> {
        self.ns(path)?;
        let mut out = String::from("\t.text\n");
        for op in ssa.block(ssa.top()).ops().collect::<Vec<_>>() {
            let Some(f) = ssa.op(op).get::<FuncOp>() else { continue };
            let Some(&r) = ssa.op(op).regions().first() else { continue };
            if ssa.region(r).blocks().is_empty() {
                continue;
            }
            if f.sym_visibility.as_deref() != Some("private") {
                out.push_str(&format!("\t.globl {}\n", f.sym_name));
            }
            out.push_str(&format!("{}:\n", f.sym_name));
            let body = self.dialects.print_asm(self.ctx, ssa, r).map_err(|e| format!("{}: 函数 {}: {e}", path.display(), f.sym_name))?;
            for l in body.lines() {
                if l.ends_with(':') { out.push_str(l) } else { out.push('\t'); out.push_str(l.trim_start()) }
                out.push('\n');
            }
        }
        Ok(out)
    }

    /// IR → 目标文件模型
    fn build(&self, path: &Path, ssa: &SsaCfg<'_>) -> Result<Object, String> {
        ObjectBuilder::new()
            .build(&ThreadMulti::default(), self.dialects, self.ctx, ssa, ssa.top(), &self.arch.layout())
            .map_err(|e| format!("{}: {e}", path.display()))
    }

    fn write_object(&self, obj: &Object) -> Result<Vec<u8>, String> {
        let mut out = Cursor::new(Vec::new());
        self.arch.writer().write(obj, &mut out).map_err(|e| e.to_string())?;
        Ok(out.into_inner())
    }
}

fn ext(path: &Path) -> &str {
    path.extension().and_then(|e| e.to_str()).unwrap_or("")
}

fn read(path: &Path) -> Result<Vec<u8>, String> {
    fs::read(path).map_err(|e| format!("读 {} 失败：{e}", path.display()))
}

fn write(path: &Path, bytes: &[u8]) -> Result<(), String> {
    fs::write(path, bytes).map_err(|e| format!("写 {} 失败：{e}", path.display()))
}

/// 源文件的文本；`.rs` 先经 rustc 生成 llvm 方言（临时文件，读完删掉）
fn source(o: &Options, arch: Arch, path: &Path) -> Result<String, String> {
    if ext(path) != "rs" {
        return String::from_utf8(read(path)?).map_err(|_| format!("{}: 不是 UTF-8 文本", path.display()));
    }
    let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("input");
    let tmp = std::env::temp_dir().join(format!("ulang-{}-{stem}.ll", std::process::id()));
    let r = compile_rust(o, arch, path, &tmp).and_then(|()| String::from_utf8(read(&tmp)?).map_err(|_| format!("{}: 不是 UTF-8 文本", tmp.display())));
    let _ = fs::remove_file(&tmp);
    r
}

/// `-l名字` → 在 `-L` 目录里找 `lib名字.a`
fn find_lib(dirs: &[PathBuf], name: &str) -> Result<PathBuf, String> {
    dirs.iter()
        .map(|d| d.join(format!("lib{name}.a")))
        .find(|p| p.is_file())
        .ok_or_else(|| format!("找不到 -l{name}（lib{name}.a，搜索目录：{}）", dirs.iter().map(|d| d.display().to_string()).collect::<Vec<_>>().join(", ")))
}

/// 输出文件名：给了 `-o` 用它，否则 `<输入>.<后缀>`
fn out_path(o: &Options, input: &Path, suffix: &str, single: bool) -> Result<PathBuf, String> {
    match &o.output {
        Some(p) if single => Ok(PathBuf::from(p)),
        Some(_) => Err("-o 与 -c / -S 同用时只能有一个输入".to_string()),
        None => Ok(PathBuf::from(input.file_name().unwrap_or_default()).with_extension(suffix)),
    }
}

/// rustc 的目标三元组（目标文件是 ELF，按 Linux 的三元组）
fn rustc_target(arch: Arch) -> &'static str {
    match arch {
        Arch::Aarch64 => "aarch64-unknown-linux-gnu",
        Arch::X86_64 => "x86_64-unknown-linux-gnu",
        Arch::I386 => "i686-unknown-linux-gnu",
        Arch::Riscv64 { .. } => "riscv64gc-unknown-linux-gnu",
        Arch::Riscv32 { .. } => "riscv32imac-unknown-none-elf",
    }
}

/// 找 rustc 后端的动态库
fn rustc_backend() -> Result<PathBuf, String> {
    if let Some(p) = std::env::var_os("ULANG_RUSTC_BACKEND") {
        return Ok(p.into());
    }
    let lib = format!("{}rustc_codegen_mliruno{}", std::env::consts::DLL_PREFIX, std::env::consts::DLL_SUFFIX);
    let exe = std::env::current_exe().map_err(|e| format!("取不到 ulang 的路径：{e}"))?;
    let dir = exe.parent().unwrap_or(Path::new("."));
    let mut candidates = vec![dir.join(&lib)];
    // 开发时：ulang 在 <仓库>/target/<profile>/，后端在 <仓库>/exts/rustc_codegen_mliruno/target/<profile>/
    if let Some(repo) = dir.parent().and_then(Path::parent) {
        for profile in ["release", "debug"] {
            candidates.push(repo.join("exts/rustc_codegen_mliruno/target").join(profile).join(&lib));
        }
    }
    candidates.iter().find(|p| p.is_file()).cloned().ok_or_else(|| {
        format!(
            "找不到 rustc 后端 {lib}（先在 exts/rustc_codegen_mliruno 里 cargo build，或用 ULANG_RUSTC_BACKEND 指定）；找过：{}",
            candidates.iter().map(|p| p.display().to_string()).collect::<Vec<_>>().join(", ")
        )
    })
}

/// `.rs` → llvm 方言 IR：调 rustc，代码生成交给 mliruno 的 rustc 后端
fn compile_rust(o: &Options, arch: Arch, input: &Path, out: &Path) -> Result<(), String> {
    let backend = rustc_backend()?;
    let mut cmd = match std::env::var_os("ULANG_RUSTC") {
        Some(rustc) => std::process::Command::new(rustc),
        None => {
            let mut c = std::process::Command::new("rustc");
            c.arg("+nightly");
            c
        }
    };
    cmd.arg(format!("-Zcodegen-backend={}", backend.display()))
        .args(["--crate-type=lib", "--edition=2024", "-Cpanic=abort", "-Ccodegen-units=1", "--emit=llvm-ir", "--target", rustc_target(arch)])
        .arg("-o")
        .arg(out)
        .arg(input);
    if o.optimize {
        cmd.arg("-O");
    }
    let status = cmd.status().map_err(|e| format!("启动 rustc 失败：{e}"))?;
    if status.success() { Ok(()) } else { Err(format!("{}: rustc 失败（{status}）", input.display())) }
}

fn run(o: &Options) -> Result<(), String> {
    let arch = Arch::new(&o.triple, o.march.as_deref(), o.mabi.as_deref())?;
    let dialects = arch.dialects(o.march.as_deref());
    let mut ctx = Context::new();
    dialects.declare_traits(&mut ctx);
    let exec = ThreadMulti::default();
    let drv = Driver { arch, pool: o.pool.clone(), fpr_spill: o.fpr_spill, dialects: &dialects, ctx: &ctx, exec: &exec };

    if o.emit_llvm {
        let rust: Vec<&Path> = o
            .inputs
            .iter()
            .filter_map(|i| match i {
                Input::File(p) if ext(p) == "rs" => Some(p.as_path()),
                _ => None,
            })
            .collect();
        if o.stop != Stop::Asm || rust.len() != o.inputs.len() {
            return Err("-emit-llvm 只用于 -S 编译 .rs".to_string());
        }
        let single = rust.len() == 1;
        for path in rust {
            compile_rust(o, arch, path, &out_path(o, path, "ll", single)?)?;
        }
        return Ok(());
    }

    let sources: Vec<&Path> = o
        .inputs
        .iter()
        .filter_map(|i| match i {
            Input::File(p) if !matches!(ext(p), "o" | "a") => Some(p.as_path()),
            _ => None,
        })
        .collect();

    if o.stop != Stop::Link {
        let single = sources.len() == 1;
        for path in sources {
            let src = source(o, arch, path)?;
            let ssa = drv.load(path, &src)?;
            if o.stop == Stop::Asm {
                write(&out_path(o, path, "s", single)?, drv.emit_asm(path, &ssa)?.as_bytes())?;
            } else {
                let obj = drv.build(path, &ssa)?;
                write(&out_path(o, path, "o", single)?, &drv.write_object(&obj)?)?;
            }
        }
        return Ok(());
    }

    let mut linker = arch.linker();
    for input in &o.inputs {
        match input {
            Input::Lib(name) => {
                let p = find_lib(&o.lib_dirs, name)?;
                linker.add_archive(&p.display().to_string(), &read(&p)?).map_err(|e| format!("{}: {e}", p.display()))?;
            }
            Input::File(p) => {
                let name = p.display().to_string();
                match ext(p) {
                    "o" => linker.add_elf(&name, read(p)?).map(|_| ()),
                    "a" => linker.add_archive(&name, &read(p)?).map(|_| ()),
                    _ => {
                        let src = source(o, arch, p)?;
                        let ssa = drv.load(p, &src)?;
                        let obj = drv.build(p, &ssa)?;
                        linker.add_object(&name, &obj).map(|_| ())
                    }
                }
                .map_err(|e| format!("{name}: {e}"))?;
            }
        }
    }
    if let Some(e) = &o.entry {
        linker.entry(e);
    }
    if let Some(p) = &o.script {
        let text = fs::read_to_string(p).map_err(|e| format!("读 {} 失败：{e}", p.display()))?;
        linker.script(&text).map_err(|e| format!("{}: {e}", p.display()))?;
    }
    let out = PathBuf::from(o.output.as_deref().unwrap_or("a.out"));
    let mut bytes = Cursor::new(Vec::new());
    linker.link(&mut bytes).map_err(|e| format!("链接失败：{e}"))?;
    write(&out, bytes.get_ref())?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&out, fs::Permissions::from_mode(0o755)).map_err(|e| format!("设置 {} 权限失败：{e}", out.display()))?;
    }
    Ok(())
}

/// 顶层的 `builtin.module` 拆掉，内容放到顶层
fn flatten_modules(ssa: &mut SsaCfg<'_>) {
    let top = ssa.top();
    let modules: Vec<_> = ssa.block(top).ops().filter(|&op| ssa.op(op).name() == "builtin.module").collect();
    for m in modules {
        if let Some(&body) = ssa.op(m).regions().first().and_then(|&r| ssa.region(r).blocks().first()) {
            ssa.block_mut(body).splice(At::Before(m));
        }
        ssa.op_mut(m).erase();
    }
}

/// 要先下降的上游方言 op（arith、index、cf、scf、func 的调用 / 返回、`memref.global` 以外的 memref）
fn high_level(n: &str) -> bool {
    n != "memref.global" && ["arith.", "index.", "cf.", "scf.", "memref.", "func.call", "func.return", "func.constant"].iter().any(|p| n.starts_with(p))
}

/// IR 里有名字满足 `pred` 的 op
fn contains(ssa: &SsaCfg<'_>, pred: impl Fn(&str) -> bool) -> bool {
    let mut stack = block_ops(ssa, ssa.top());
    while let Some(o) = stack.pop() {
        if pred(ssa.op(o).name()) {
            return true;
        }
        for &r in ssa.op(o).regions() {
            for &b in ssa.region(r).blocks() {
                stack.extend(block_ops(ssa, b));
            }
        }
    }
    false
}

/// 块里的 op
fn block_ops(ssa: &SsaCfg<'_>, b: mliruno::context::BlockId) -> Vec<mliruno::context::OpId> {
    ssa.block(b).ops().collect()
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let o = match Options::parse(&args) {
        Ok(Some(o)) => o,
        Ok(None) => {
            println!("{HELP}");
            return ExitCode::SUCCESS;
        }
        Err(e) => {
            eprintln!("ulang: error: {e}");
            return ExitCode::FAILURE;
        }
    };
    match run(&o) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("ulang: error: {e}");
            ExitCode::FAILURE
        }
    }
}
