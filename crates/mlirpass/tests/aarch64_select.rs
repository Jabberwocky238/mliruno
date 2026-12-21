//! aarch64 选指令里 aarch64 自己的规则（`llvm_to_aarch64/`），连同规则表的延后（`RuleTable::defer`）：链上的 op
//! 先不转换、由吃掉它的规则一起选。

use mlircontext::Context;
use mlirformat::{dialect, Dialects};
use mlirpass::{LlvmToAarch64, PassCx, PassManager};

fn select(ir: &str) -> String {
    let mut ds = Dialects::new();
    ds.add(dialect!(Builtin));
    ds.add(dialect!(Llvm));
    ds.add(mlirformat::dialects::aarch64::Aarch64::default());
    let mut ctx = Context::new();
    ds.declare_traits(&mut ctx);
    let exec = moremath::ThreadMulti::default();
    let mut ssa = ds.parse(&ctx, ir, &exec).unwrap();
    PassManager::new().add(LlvmToAarch64::new()).run(PassCx::new(&ctx, &ds), &mut ssa, &exec).unwrap();
    ds.print(&ctx, &ssa, false, &exec)
}

/// `((x ^ y) & m) ^ y`；`m` 为 `None` 时掩码是常量 0xff；`reuse` 时内层 `xor` 还另有用处（加到结果上）
fn merge(m_const: bool, reuse: bool) -> String {
    let m = if m_const { "%k" } else { "%m" };
    let (tail, ret) = if reuse { ("  %u = llvm.add %r, %t : i64\n", "%u") } else { ("", "%r") };
    format!(
        "module {{
  llvm.func @f(%x: i64, %y: i64, %m: i64) -> i64 {{
  %k = llvm.mlir.constant(255 : i64) : i64
  %t = llvm.xor %x, %y : i64
  %a = llvm.and %t, {m} : i64
  %r = llvm.xor %a, %y : i64
{tail}  llvm.return {ret} : i64
  }}
}}
"
    )
}

/// 正例：掩码合并选成 `and` + `bic` + `orr`，原来的两个 `eor` 都不出
#[test]
fn masked_merge_unfolds_to_bic() {
    let out = select(&merge(false, false));
    assert!(out.contains("aarch64.bic_shift"), "{out}");
    assert!(!out.contains("aarch64.eor"), "{out}");
}

/// 反例：掩码是常量，不展开（同 LLVM unfoldMaskedMerge）
#[test]
fn constant_mask_not_unfolded() {
    let out = select(&merge(true, false));
    assert!(!out.contains("aarch64.bic"), "{out}");
    assert!(out.contains("aarch64.eor"), "{out}");
}

/// 反例：内层 `xor` 还有别的用处，不算掩码合并；链上的 op 都不延后、照常各自转换（不残留没转换的 llvm op）
#[test]
fn shared_inner_xor_not_deferred() {
    let out = select(&merge(false, true));
    assert!(!out.contains("aarch64.bic"), "{out}");
    assert!(!out.contains("llvm.xor") && !out.contains("llvm.and"), "{out}");
}
