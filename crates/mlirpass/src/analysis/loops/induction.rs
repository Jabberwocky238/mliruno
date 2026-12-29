//! 归纳变量的查询：一个值比另一个多多少、按指针计数的循环出口。

use mlircontext::ValueId;
use mlirformat::dialects::llvm;
use mlircontext::StaticSingleAssignment;
use mlirformat::ConstQuery;

use crate::layout::{gep_offset, LlvmLayout, P64};

/// `v` 是 `base + C`（`llvm.add`，常量在哪边都行）时的 `C`；`v == base` 时为 0
pub(crate) fn offset_from(ssa: &StaticSingleAssignment<'_>, v: ValueId, base: ValueId) -> Option<u64> {
    if v == base {
        return Some(0);
    }
    let a = ssa.value(v).defining::<llvm::AddOp>()?;
    if a.lhs == base {
        ssa.const_u64(a.rhs)
    } else if a.rhs == base {
        ssa.const_u64(a.lhs)
    } else {
        None
    }
}

/// `v` 是 `base` 加常量字节偏移（常量下标的 `getelementptr`，可多层）时的偏移；`v == base` 时为 0
pub(crate) fn ptr_offset(ssa: &StaticSingleAssignment<'_>, mut v: ValueId, base: ValueId) -> Option<i64> {
    let mut off = 0i64;
    for _ in 0..8 {
        if v == base {
            return Some(off);
        }
        let g = ssa.value(v).defining::<llvm::GEPOp>()?;
        off = off.checked_add(gep_offset(ssa, &g, &LlvmLayout::<P64>::new())?)?;
        v = g.base;
    }
    None
}

/// 指针归纳变量的计数出口（切片迭代器）：循环头块参数 `args[j]` 初值 `init[j]`、回边传 `args[j] + c`，出口比较
/// `icmp eq/ne args[j], init[j] + n`（`n`、`c` 是常量字节偏移、`n` 是 `c` 的正整数倍）；给出（j，c，n）
pub(crate) fn pointer_exit(ssa: &StaticSingleAssignment<'_>, cmp: &llvm::ICmpOp, args: &[ValueId], init: &[ValueId], next: &[ValueId]) -> Option<(usize, u64, u64)> {
    if !matches!(cmp.predicate, llvm::ICmpPredicate::Eq | llvm::ICmpPredicate::Ne) {
        return None;
    }
    for (x, end) in [(cmp.lhs, cmp.rhs), (cmp.rhs, cmp.lhs)] {
        let Some(j) = args.iter().position(|&a| a == x) else { continue };
        let Some(step) = ptr_offset(ssa, next[j], x).filter(|&c| c > 0) else { continue };
        let Some(n) = ptr_offset(ssa, end, init[j]).filter(|&n| n > 0 && n % step == 0) else { continue };
        return Some((j, u64::try_from(step).ok()?, u64::try_from(n).ok()?));
    }
    None
}
