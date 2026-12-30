//! 可能展开的调用在 x86 上走完选指令与寄存器分配：直接、间接两种都出 `call`，返回值接到正常返回的块。
#![cfg(feature = "dialect-x86")]

use mlircontext::{Context, StaticSingleAssignment};
use mlirformat::dialects::{func::FuncOp, x86::X86};
use mlirformat::{Dialects, dialect};
use mlirpass::{Behaviors, LlvmToX86, PassCx, PassManager, X86ExtElim, X86RegAlloc};

/// 经 `target` 调用、展开时原样续抛的函数；`attrs` 为函数属性。成功时为汇编
fn lower(target: &str, sig: &str, attrs: &str) -> Result<String, String> {
    let ir = format!(
        "module {{\n  llvm.func @g(i64) -> i64\n  llvm.func @p(...) -> i32\n  llvm.func @f(%x: i64, %f: !llvm.ptr) -> i64 {attrs} {{\n    %r = llvm.invoke {target}(%x) to ^ok unwind ^bad : {sig}\n  ^ok:\n    %s = llvm.add %r, %x : i64\n    llvm.return %s : i64\n  ^bad:\n    %e = llvm.landingpad cleanup : !llvm.struct<(ptr, i32)>\n    llvm.resume %e : !llvm.struct<(ptr, i32)>\n  }}\n}}\n"
    );
    let mut ds = Dialects::new();
    ds.add(dialect!(Builtin));
    ds.add(dialect!(Func));
    ds.add(dialect!(Llvm));
    ds.add(<X86>::default());
    let mut ctx = Context::new();
    ds.declare(&mut ctx);
    let behaviors = Behaviors::upstream(&ds);
    let exec = functable::MultiThreadExecutor::default();
    let mut cfg = ds.parse((&exec, &ctx), &ir).unwrap();
    let mut ssa = StaticSingleAssignment::new(&mut cfg);
    PassManager::new().add(LlvmToX86::new()).add(X86ExtElim::new()).add(X86RegAlloc::new()).run((&exec, PassCx::new(&ctx, &ds, &behaviors)), &mut ssa).map_err(|e| e.to_string())?;
    let f = ssa.block(ssa.cfg().top()).ops().flat_map(|o| ssa.op(o).preorder().collect::<Vec<_>>()).find(|&o| ssa.op(o).get::<FuncOp>().is_some_and(|f| f.sym_name == "f")).unwrap();
    ds.print_asm(&ctx, &ssa, ssa.op(f).regions()[0]).map_err(|e| e.to_string())
}

const PERSONALITY: &str = "attributes {personality = @p}";

/// 正例：直接调用出 `call g`，间接调用出 `call <寄存器>`；落地块续抛
#[test]
fn direct_and_indirect_invoke() {
    let out = lower("@g", "(i64) -> i64", PERSONALITY).unwrap();
    assert!(out.contains("call g\n") && out.contains("call _Unwind_Resume"), "{out}");
    let out = lower("%f", "!llvm.ptr, (i64) -> i64", PERSONALITY).unwrap();
    assert!(out.lines().any(|l| l.trim().starts_with("call r")) && !out.contains("call g") && out.contains("call _Unwind_Resume"), "{out}");
}

/// 反例：函数没有 personality 时落地块无从标记，不转换
#[test]
fn no_personality_is_rejected() {
    assert!(lower("@g", "(i64) -> i64", "").is_err());
}
