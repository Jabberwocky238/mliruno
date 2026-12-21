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

/// `zext(a) * zext(b)`（源 `iN`）；`add` 时乘积再加 `%c`（让给乘加合成）
fn widen_mul(n: u32, add: bool) -> String {
    let (tail, ret) = if add { ("  %s = llvm.add %p, %c : i64\n", "%s") } else { ("", "%p") };
    format!(
        "module {{
  llvm.func @f(%a: i{n}, %b: i{n}, %c: i64) -> i64 {{
  %x = llvm.zext %a : i{n} to i64
  %y = llvm.zext %b : i{n} to i64
  %p = llvm.mul %x, %y : i64
{tail}  llvm.return {ret} : i64
  }}
}}
"
    )
}

/// 正例：两边是 `i32` 的零扩展，选成 `umaddl`（`umull`），两个 `zext` 不再单独出 `ubfm`
#[test]
fn zext_i32_mul_selects_umull() {
    let out = select(&widen_mul(32, false));
    assert!(out.contains("aarch64.umaddl"), "{out}");
    assert!(!out.contains("aarch64.ubfm"), "{out}");
}

/// 反例：源是 `i16`（低 32 位不等于零扩展值的约定不同），不用 `umull`；`zext` 照常转换、不残留
#[test]
fn zext_i16_mul_not_umull() {
    let out = select(&widen_mul(16, false));
    assert!(!out.contains("aarch64.umaddl"), "{out}");
    assert!(!out.contains("llvm.zext") && !out.contains("llvm.mul"), "{out}");
}

/// 反例：乘积只给同块一个 `add` 用，让给乘加合成（`madd`），不出 `umull`
#[test]
fn mul_feeding_add_left_to_madd() {
    let out = select(&widen_mul(32, true));
    assert!(!out.contains("aarch64.umaddl"), "{out}");
    assert!(out.contains("aarch64.madd"), "{out}");
}

/// `cond_br` 以 `icmp p, a, b` 与 `icmp q, c, d` 的 `and` 为条件（`zero` 时两边都和 0 比）
fn and_branch(p: u32, q: u32, zero: bool) -> String {
    let (b, d) = if zero { ("%z", "%z") } else { ("%b", "%d") };
    format!(
        "module {{
  llvm.func @f(%a: i64, %b: i64, %c: i64, %d: i64) -> i64 {{
  %z = llvm.mlir.constant(0 : i64) : i64
  %x = \"llvm.icmp\"(%a, {b}) <{{predicate = {p} : i64}}> : (i64, i64) -> i1
  %y = \"llvm.icmp\"(%c, {d}) <{{predicate = {q} : i64}}> : (i64, i64) -> i1
  %t = llvm.and %x, %y : i1
  \"llvm.cond_br\"(%t)[^bb1, ^bb2] <{{operandSegmentSizes = array<i32: 1, 0, 0>}}> : (i1) -> ()
^bb1:
  llvm.return %a : i64
^bb2:
  llvm.return %c : i64
  }}
}}
"
    )
}

/// 正例：两个一般比较之与给 `cond_br`：`cmp` + `ccmp`，`and`、比较不物化（没有 `cset`）
#[test]
fn compare_and_selects_ccmp_chain() {
    let out = select(&and_branch(2, 8, false));
    assert!(out.contains("aarch64.ccmp"), "{out}");
    assert!(!out.contains("aarch64.csinc") && !out.contains("llvm.and") && !out.contains("llvm.icmp"), "{out}");
}

/// 反例：两边都是和 0 比相等，照 LLVM 拆成两次跳转（`cbz`），不走 `ccmp` 链
#[test]
fn zero_tests_split_not_ccmp() {
    let out = select(&and_branch(0, 0, true));
    assert!(!out.contains("aarch64.ccmp"), "{out}");
    assert!(!out.contains("llvm.and") && !out.contains("llvm.icmp"), "{out}");
}
