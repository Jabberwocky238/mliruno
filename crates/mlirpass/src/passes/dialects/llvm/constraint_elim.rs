//! `ConstraintElimination`（`llvm-constraint-elim`，仿 LLVM 的 ConstraintElimination）：用支配着它的条件推出无符号
//! 比较的结果，换成常量（之后 instcombine 与分支化简删掉死分支，例如切片下标的越界检查）。
//!
//! - 事实：块 `B` 只有一个前驱、前驱以 `llvm.cond_br` 分出两个不同的去向时，条件（或它的否定）在 `B` 及它支配的块里
//!   成立。只用无符号比较与 `eq`。
//! - 值分解成整数线性式（所有变量 ≥ 0，即无符号值）：常量；`zext x` = x；`lshr x, k` 引入变量 h 并记
//!   `2^k·h ≤ x ≤ 2^k·h + 2^k - 1`；`add x, -c` = x - c、`sub x, y` = x - y——这两种只在不回绕时成立，不回绕的条件
//!   （x ≥ c、x ≥ y）同样要证出来才用；`add x, y`（含正常数）、`shl x, k`、`mul x, c` 的值仍是变量 v，另记总成立的
//!   上界事实 v ≤ x + y / 2^k·x / c·x（无符号回绕只会变小），例如由 i < 16 推出 4i + 3 < 64；其余的值本身是一个变量。
//! - 证明：把要证的不等式取反加进事实，用 Fourier–Motzkin 消元找矛盾（整数上收紧：`a < b` 写成 `a - b + 1 ≤ 0`，
//!   消元后按系数的最大公约数取整）。比较能证真或证假时换成 `i1` 常量。
//! - 每个变量另加整数范围分析（`IntRanges`）给出的无符号上下界作事实。


use functable::Executor;
use mlircontext::{AttrData, OpId, Traits};
use mlirformat::dialects::llvm::self;
use mlircontext::{At, StaticSingleAssignment};

use crate::analysis::decide_by_constraints;
use crate::passes::conversions::Build;

use crate::analysis::Cfg;
use crate::analysis::IntRanges;
use crate::passes::manager::{isolated_children, run_each};
use crate::{Pass, PassCx, PassError};

/// 用支配条件折无符号比较
#[derive(Default)]
pub struct ConstraintElimination;

impl ConstraintElimination {
    pub fn new() -> Self {
        Self
    }
}

impl<E: Executor + Sync> Pass<E> for ConstraintElimination {
    fn name(&self) -> &str {
        "llvm-constraint-elim"
    }

    fn per_function(&self) -> bool {
        true
    }

    fn run(&self, (exec, cx): (&E, PassCx<'_>), ssa: &mut StaticSingleAssignment<'_>, op: OpId) -> Result<(), PassError> {
        let ctx = cx.ctx();
        if !ctx.has_trait(ssa.op(op).data(), Traits::IS_ISOLATED_FROM_ABOVE) || ssa.op(op).is::<mlirformat::dialects::builtin::ModuleOp>() {
            let children = isolated_children(ctx, ssa, op);
            return run_each((exec, cx), self, ssa, children);
        }
        let rng = IntRanges::analyze(ssa, op);
        for r in ssa.op(op).regions().to_vec() {
            let Some(cfg) = Cfg::new(ssa, r) else { continue };
            let decided = decide_by_constraints(ssa, &cfg, &rng);
            for (o, k) in decided {
                let res = ssa.op(o).results()[0];
                let c = Build::new(ssa, cx.dialects()).value(&llvm::ConstantOp { value: ctx.attr(AttrData::Bool(k)), res: mlircontext::Ty::I1, ..Default::default() }, At::Before(o));
                ssa.value_mut(res).replace_all_uses(c);
                ssa.op_mut(o).erase();
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use mlircontext::Context;
    use mlirformat::{dialect, Dialects};

    use super::*;
    use crate::PassManager;

    /// base64 编码：入口 len > 26（instcombine 把 usub.sat(len, 26) > 0 改成这样），循环 i ≤ usub.sat(len, 26)：切片 [i..i+26]
    /// 的两处检查（i > i + 26 回绕、len ≥ i + 26）都证得出
    #[test]
    fn saturating_sub_bound() {
        let got = run(r#"llvm.func @g(i64)
llvm.func @f(%len: i64) {
  %c26 = llvm.mlir.constant(26 : i64) : i64
  %c24 = llvm.mlir.constant(24 : i64) : i64
  %z = llvm.mlir.constant(0 : i64) : i64
  %s = llvm.intr.usub.sat(%len, %c26) : (i64, i64) -> i64
  %ok = llvm.icmp "ugt" %len, %c26 : i64
  llvm.cond_br %ok, ^bb1(%z : i64), ^bb5
^bb1(%i: i64):
  %in = llvm.icmp "uge" %s, %i : i64
  llvm.cond_br %in, ^bb2, ^bb5
^bb2:
  %e = llvm.add %i, %c26 : i64
  %wrap = llvm.icmp "ugt" %i, %e : i64
  llvm.cond_br %wrap, ^bb4, ^bb3
^bb3:
  %fits = llvm.icmp "uge" %len, %e : i64
  llvm.cond_br %fits, ^bb6, ^bb4
^bb6:
  llvm.call @g(%i) : (i64) -> ()
  %n = llvm.add %i, %c24 : i64
  llvm.br ^bb1(%n : i64)
^bb4:
  llvm.call @g(%z) : (i64) -> ()
  llvm.unreachable
^bb5:
  llvm.return
}
"#);
        assert_eq!(got.matches("llvm.icmp").count(), 2, "入口与循环条件留着，两处切片检查折成常量：{got}");
    }

    fn run(src: &str) -> String {
        run_with(src, ConstraintElimination::new())
    }

    fn run_with(src: &str, pass: ConstraintElimination) -> String {
        let mut ds = Dialects::new();
        ds.add(dialect!(Builtin));
        ds.add(dialect!(Llvm));
        let mut ctx = Context::new();
        ds.declare(&mut ctx);
        let mut cfg = ds.parse((&crate::test_exec(), &ctx), src).unwrap();
        let mut ssa = StaticSingleAssignment::new(&mut cfg);
        PassManager::new().add(pass).run((&crate::test_exec(), PassCx::new(&ctx, &ds)), &mut ssa).unwrap();
        ds.print((&crate::test_exec(), &ctx), &ssa, false)
    }

    /// `for i in 0..n/2 { xs.swap(i, n-1-i) }`：从 `i < n/2` 推出 `i < n` 与 `n-1-i < n`，两个越界检查都折成真；
    /// 与 `n/2` 无关的 `i < m` 留下
    /// crc32fast update_fast_16：外层 while len >= 64，里层 for _ in 0..4 { 读 block[3]（len > 3）; len -= 16（len > 15） }：
    /// 里层循环头的归纳事实 len = len0 − 16·k、len0 ≥ 64、k < 4 推出 len ≥ 16，两处越界检查都折成真
    #[test]
    fn induction_len_minus_16k() {
        let src = r#"llvm.func @p()
llvm.func @f(%n: i64) -> i64 {
  %c0 = llvm.mlir.constant(0 : i64) : i64
  %c1 = llvm.mlir.constant(1 : i64) : i64
  %c3 = llvm.mlir.constant(3 : i64) : i64
  %c4 = llvm.mlir.constant(4 : i64) : i64
  %c15 = llvm.mlir.constant(15 : i64) : i64
  %c64 = llvm.mlir.constant(64 : i64) : i64
  %m16 = llvm.mlir.constant(-16 : i64) : i64
  llvm.br ^bb1(%n : i64)
^bb1(%len: i64):
  %big = llvm.icmp "uge" %len, %c64 : i64
  llvm.cond_br %big, ^bb2(%len, %c0 : i64, i64), ^bb9
^bb2(%l: i64, %k: i64):
  %more = llvm.icmp "ult" %k, %c4 : i64
  llvm.cond_br %more, ^bb3, ^bb1(%l : i64)
^bb3:
  %ok3 = llvm.icmp "ugt" %l, %c3 : i64
  llvm.cond_br %ok3, ^bb4, ^bb8
^bb4:
  %ok15 = llvm.icmp "ugt" %l, %c15 : i64
  llvm.cond_br %ok15, ^bb5, ^bb8
^bb5:
  %l2 = llvm.add %l, %m16 : i64
  %k2 = llvm.add %k, %c1 : i64
  llvm.br ^bb2(%l2, %k2 : i64, i64)
^bb8:
  llvm.call @p() : () -> ()
  llvm.unreachable
^bb9:
  llvm.return %len : i64
}
"#;
        let got = run(src);
        assert!(!got.contains("\"ugt\""), "两处越界检查都该折掉：{got}");
    }

    #[test]
    fn reverse_bounds() {
        let src = r#"llvm.func @f(%n: i64, %m: i64) -> i64 {
  %c0 = llvm.mlir.constant(0 : i64) : i64
  %c1 = llvm.mlir.constant(1 : i64) : i64
  %cm1 = llvm.mlir.constant(-1 : i64) : i64
  %h = llvm.lshr %n, %c1 : i64
  %n1 = llvm.add %n, %cm1 : i64
  llvm.br ^bb1(%c0 : i64)
^bb1(%i: i64):
  %go = llvm.icmp "ugt" %h, %i : i64
  llvm.cond_br %go, ^bb2, ^bb3
^bb2:
  %j = llvm.sub %n1, %i : i64
  %a = llvm.icmp "ugt" %n, %i : i64
  %b = llvm.icmp "ugt" %n, %j : i64
  %c = llvm.icmp "ult" %i, %m : i64
  %ab = llvm.and %a, %b : i1
  %abc = llvm.and %ab, %c : i1
  %next = llvm.add %i, %c1 : i64
  llvm.cond_br %abc, ^bb1(%next : i64), ^bb3
^bb3:
  llvm.return %c0 : i64
}
"#;
        let out = run(src);
        assert!(!out.contains("icmp \"ugt\" %arg0, %"), "{out}");
        assert!(out.contains("icmp \"ult\""), "{out}");
    }

    /// 没有支配条件：`and a, 15` 的范围是 [0, 15]（整数范围分析），`x < 16` 折成真、`x > 15` 折成假
    #[test]
    fn range_facts() {
        let src = r#"llvm.func @f(%a: i64) -> i1 {
  %c15 = llvm.mlir.constant(15 : i64) : i64
  %c16 = llvm.mlir.constant(16 : i64) : i64
  %x = llvm.and %a, %c15 : i64
  %lt = llvm.icmp "ult" %x, %c16 : i64
  %gt = llvm.icmp "ugt" %x, %c15 : i64
  %r = llvm.xor %lt, %gt : i1
  llvm.return %r : i1
}
"#;
        let out = run(src);
        assert!(!out.contains("llvm.icmp"), "{out}");
    }

    /// sha1 取数据的下标：由 `i < 16` 推出 `4i + 3 < 64`（shl / add 的值 ≤ 线性式，回绕只会变小）；`4i + 3 < 63` 推不出，留下
    #[test]
    fn scaled_index() {
        let src = r#"llvm.func @f(%i: i64) -> i1 {
  %c2 = llvm.mlir.constant(2 : i64) : i64
  %c3 = llvm.mlir.constant(3 : i64) : i64
  %c16 = llvm.mlir.constant(16 : i64) : i64
  %c63 = llvm.mlir.constant(63 : i64) : i64
  %c64 = llvm.mlir.constant(64 : i64) : i64
  %f = llvm.mlir.constant(false) : i1
  %go = llvm.icmp "ult" %i, %c16 : i64
  llvm.cond_br %go, ^bb1, ^bb2
^bb1:
  %m = llvm.shl %i, %c2 : i64
  %k = llvm.add %m, %c3 : i64
  %t = llvm.icmp "ult" %k, %c64 : i64
  %u = llvm.icmp "ult" %k, %c63 : i64
  %r = llvm.and %t, %u : i1
  llvm.return %r : i1
^bb2:
  llvm.return %f : i1
}
"#;
        let out = run(src);
        assert_eq!(out.matches("llvm.icmp").count(), 2, "{out}");
    }

    /// deflate find_match 的 `len - 1 < 258` 之后读 `dict[(probe - 1) + len]`（probe = next & 0x7fff）：
    /// probe 可能是 0，中间的 probe - 1 会回绕，但整个和在 [0, 33024] 里，越界检查 `< 33026` 折成真；`< 33024` 证不出，留下。
    #[test]
    fn addflat_wrapping_inner_add() {
        let src = r#"llvm.func @f(%next: i64, %len: i32) -> i1 {
  %m1 = llvm.mlir.constant(-1 : i64) : i64
  %c258 = llvm.mlir.constant(258 : i64) : i64
  %mask = llvm.mlir.constant(32767 : i64) : i64
  %dict = llvm.mlir.constant(33026 : i64) : i64
  %small = llvm.mlir.constant(33024 : i64) : i64
  %f = llvm.mlir.constant(false) : i1
  %l = llvm.zext %len : i32 to i64
  %l1 = llvm.add %l, %m1 : i64
  %ok = llvm.icmp "ult" %l1, %c258 : i64
  llvm.cond_br %ok, ^bb1, ^bb2
^bb1:
  %p = llvm.and %next, %mask : i64
  %p1 = llvm.add %p, %m1 : i64
  %l2 = llvm.zext %len : i32 to i64
  %i = llvm.add %p1, %l2 : i64
  %in = llvm.icmp "ult" %i, %dict : i64
  %in2 = llvm.icmp "ult" %i, %small : i64
  %r = llvm.and %in, %in2 : i1
  llvm.return %r : i1
^bb2:
  llvm.return %f : i1
}
"#;
        let on = run(src);
        assert_eq!(on.matches("llvm.icmp").count(), 2, "{on}");
        assert!(on.contains("%c33024") || on.contains("33024 : i64"), "{on}");
    }
}
