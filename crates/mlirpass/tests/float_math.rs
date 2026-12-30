//! 浮点数学的公共选指令（`behaviors/select/fmath.rs`）：有专用指令的目标直接用，没有的用基本指令展开，位放不进一个
//! 通用寄存器的调 C 库。
#![cfg(all(feature = "dialect-aarch64", feature = "dialect-x86", feature = "dialect-riscv"))]

use mlircontext::StaticSingleAssignment;
use std::num::NonZeroUsize;

use functable::MultiThreadExecutor;
use mlircontext::Context;
use mlirformat::dialects::{aarch64::Aarch64, func::FuncOp, riscv, x86::X86};
use mlirformat::{Dialect, Dialects, dialect};
use mlirpass::{Aarch64RegAlloc, Aarch64Sched, Behaviors, LlvmToAarch64, LlvmToRiscv, LlvmToX86, Pass, PassCx, PassManager, RiscvSched, X86ExtElim, X86RegAlloc, X86Sched};

/// 只用调用线程的执行器
fn one_thread() -> MultiThreadExecutor {
    MultiThreadExecutor::from(NonZeroUsize::MIN)
}

/// 选指令再调度：产出的 op 没在调度表里登记就报错
fn select(target: impl Dialect + 'static, pass: impl Pass<functable::MultiThreadExecutor> + 'static, sched: impl Pass<functable::MultiThreadExecutor> + 'static, ir: &str) -> String {
    let mut ds = Dialects::new();
    ds.add(dialect!(Builtin));
    ds.add(dialect!(Llvm));
    ds.add(target);
    let mut ctx = Context::new();
    ds.declare(&mut ctx);
    let behaviors = Behaviors::upstream(&ds);
    let exec = one_thread();
    let mut cfg = ds.parse((&exec, &ctx), ir).unwrap();
    let mut ssa = StaticSingleAssignment::new(&mut cfg);
    PassManager::new().add(pass).add(sched).run((&exec, PassCx::new(&ctx, &ds, &behaviors)), &mut ssa).unwrap();
    ds.print((&exec, &ctx), &ssa, false)
}

fn aarch64(ir: &str) -> String {
    select(Aarch64::default(), LlvmToAarch64::new(), Aarch64Sched::new(), ir)
}

fn x86(ir: &str) -> String {
    select(<X86>::default(), LlvmToX86::new(), X86Sched::new(), ir)
}

fn rv64(ir: &str) -> String {
    select(riscv::Riscv::<riscv::Rv64>::default(), <LlvmToRiscv>::rv64(), RiscvSched::new(), ir)
}

fn rv32(ir: &str) -> String {
    select(riscv::Riscv::<riscv::Rv32>::default(), LlvmToRiscv::<riscv::Rv32>::rv32_with(riscv::FloatAbi::Double), RiscvSched::new(), ir)
}

fn unary(op: &str, t: &str) -> String {
    format!("module {{\n  llvm.func @f(%x: {t}) -> {t} {{\n  %r = llvm.intr.{op}(%x) : ({t}) -> {t}\n  llvm.return %r : {t}\n  }}\n}}\n")
}

fn binary(op: &str, t: &str) -> String {
    format!("module {{\n  llvm.func @f(%x: {t}, %y: {t}) -> {t} {{\n  %r = llvm.intr.{op}(%x, %y) : ({t}, {t}) -> {t}\n  llvm.return %r : {t}\n  }}\n}}\n")
}

const ROUNDS: [&str; 4] = ["floor", "ceil", "trunc", "roundeven"];

/// 正例：aarch64 每种舍入一条 `frint`，最小 / 最大一条 `fmin` / `fmax`
#[test]
fn aarch64_has_the_instructions() {
    for t in ["f32", "f64"] {
        for op in ROUNDS {
            let out = aarch64(&unary(op, t));
            assert_eq!(out.matches("aarch64.frint").count(), 1, "{out}");
            assert!(!out.contains("aarch64.fcvt"), "{out}");
        }
        assert!(aarch64(&binary("minimum", t)).contains("aarch64.fmin"));
        assert!(aarch64(&binary("maximum", t)).contains("aarch64.fmax"));
    }
}

/// 正例：x86（SSE2）与 rv64 没有舍入指令，就地展开，不调库
#[test]
fn expanded_without_the_instructions() {
    for t in ["f32", "f64"] {
        for op in ROUNDS {
            for (out, call) in [(x86(&unary(op, t)), "x86.call"), (rv64(&unary(op, t)), "riscv.call")] {
                assert!(!out.contains(call) && !out.contains("llvm."), "{op} {t}: {out}");
            }
        }
        for op in ["minimum", "maximum"] {
            let out = x86(&binary(op, t));
            assert!(!out.contains("x86.call") && !out.contains("llvm."), "{op} {t}: {out}");
        }
    }
}

/// 正例：三个目标的平方根都是一条指令
#[test]
fn square_root_is_one_instruction() {
    let ir = unary("sqrt", "f64");
    assert_eq!(aarch64(&ir).matches("aarch64.fsqrt").count(), 1);
    assert_eq!(x86(&ir).matches("x86.sqrtsd_rr").count(), 1);
    assert_eq!(rv64(&ir).matches("riscv.fsqrt_d").count(), 1);
}

/// 反例：rv32 的 `f64` 放不进一个通用寄存器，不展开、调 `floor`；`f32` 放得下，照常展开
#[test]
fn wider_than_a_register_calls_the_library() {
    let out = rv32(&unary("floor", "f64"));
    assert!(out.contains("riscv.call") && out.contains("floor"), "{out}");
    let out = rv32(&unary("floor", "f32"));
    assert!(!out.contains("riscv.call"), "{out}");
}

/// 经寄存器分配后的 x86 汇编
fn x86_asm(ir: &str) -> String {
    let mut ds = Dialects::new();
    ds.add(dialect!(Builtin));
    ds.add(dialect!(Func));
    ds.add(dialect!(Llvm));
    ds.add(<X86>::default());
    let mut ctx = Context::new();
    ds.declare(&mut ctx);
    let behaviors = Behaviors::upstream(&ds);
    let exec = one_thread();
    let mut cfg = ds.parse((&exec, &ctx), ir).unwrap();
    let mut ssa = StaticSingleAssignment::new(&mut cfg);
    PassManager::new().add(LlvmToX86::new()).add(X86ExtElim::new()).add(X86Sched::new()).add(X86RegAlloc::new()).run((&exec, PassCx::new(&ctx, &ds, &behaviors)), &mut ssa).unwrap();
    let f = ssa.block(ssa.cfg().top()).ops().flat_map(|o| ssa.op(o).preorder().collect::<Vec<_>>()).find(|&o| ssa.op(o).is::<FuncOp>()).unwrap();
    ds.print_asm(&ctx, &ssa, ssa.op(f).regions()[0]).unwrap()
}

fn to_float(op: &str, from: &str, to: &str) -> String {
    format!("module {{\n  llvm.func @f(%x: {from}) -> {to} {{\n  %r = llvm.{op} %x : {from} to {to}\n  llvm.return %r : {to}\n  }}\n}}\n")
}

/// 正例：`u32` 转浮点先零扩展、按 64 位转（按 32 位转时 2^31 以上得负数）；反例：`i32` 要符号扩展，不能零扩展
#[test]
fn x86_u32_converts_as_64_bits() {
    for (to, insn) in [("f64", "cvtsi2sd"), ("f32", "cvtsi2ss")] {
        let out = x86_asm(&to_float("uitofp", "i32", to));
        let line = out.lines().find(|l| l.contains(insn)).unwrap_or_else(|| panic!("{out}"));
        assert!(line.contains(", r"), "{out}");
        assert!(!out.contains("movsxd"), "{out}");
        assert!(x86_asm(&to_float("sitofp", "i32", to)).contains("movsxd"));
    }
}

/// 经寄存器分配后的 aarch64 汇编
fn aarch64_asm(ir: &str) -> String {
    let mut ds = Dialects::new();
    ds.add(dialect!(Builtin));
    ds.add(dialect!(Func));
    ds.add(dialect!(Llvm));
    ds.add(Aarch64::default());
    let mut ctx = Context::new();
    ds.declare(&mut ctx);
    let behaviors = Behaviors::upstream(&ds);
    let exec = one_thread();
    let mut cfg = ds.parse((&exec, &ctx), ir).unwrap();
    let mut ssa = StaticSingleAssignment::new(&mut cfg);
    PassManager::new().add(LlvmToAarch64::new()).add(Aarch64RegAlloc::new()).run((&exec, PassCx::new(&ctx, &ds, &behaviors)), &mut ssa).unwrap();
    let f = ssa.block(ssa.cfg().top()).ops().flat_map(|o| ssa.op(o).preorder().collect::<Vec<_>>()).find(|&o| ssa.op(o).is::<FuncOp>()).unwrap();
    ds.print_asm(&ctx, &ssa, ssa.op(f).regions()[0]).unwrap()
}

fn fmul(ty: &str) -> String {
    format!("module {{\n  llvm.func @f(%a: {ty}, %b: {ty}) -> {ty} {{\n  %r = llvm.fmul %a, %b : {ty}\n  llvm.return %r : {ty}\n  }}\n}}\n")
}

/// 分配只填编号，不改寄存器的种类。正例：标量在 `d` / `s` 里算；反例：向量才写成 `v<n>.<排列>`
#[test]
fn aarch64_regalloc_keeps_the_register_kind() {
    for (ty, reg) in [("f64", 'd'), ("f32", 's')] {
        let out = aarch64_asm(&fmul(ty));
        assert!(out.contains(&format!("fmul {reg}")) && !out.contains("fmul v"), "{ty}：{out}");
    }
    let out = aarch64_asm(&fmul("vector<2xf64>"));
    assert!(out.contains("fmul v") && out.contains(".2d"), "{out}");
}
