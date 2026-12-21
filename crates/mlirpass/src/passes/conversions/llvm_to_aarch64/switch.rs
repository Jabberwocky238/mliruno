//! 稠密的 `switch` 查表跳（同 LLVM 的跳转表）：`br_table` 只有 aarch64 有。
//!
//! `switch` 的规则（优先级高于公共规则）照公共下降的次序走：备值（[`switch_prepare`]）→ 区间 / 位测试
//! （[`switch_clusters`]）→ 稠密时查表 → 否则比较（[`switch_compare`]）。

use crate::behaviors::{jump, switch_clusters, switch_compare, switch_prepare, Case, Dest, ISelExp, Test};
use mlircontext::{BlockId, OpId, ValueId};
use mlirformat::dialects::llvm;
use mlirformat::dialects::llvm::ICmpPredicate;

use crate::behaviors::ISel;
use super::emit::Emit;

/// 公共选指令辅助函数的目标参数
type A64<'r, 's, 'a> = Emit<'r, 's, 'a>;
use mlirformat::At;
use crate::{Rewriter, Rule, RuleTable};

/// 跳转表至少这么多个 case（同 LLVM `-min-jump-table-entries` 的缺省 4）
const TABLE_MIN: usize = 4;
/// 跳转表至多这么多项
const TABLE_MAX: i128 = 4096;
/// 跳转表的密度下限（case 数 / 表长，百分比；同 LLVM 非 optsize 的 40%）
const TABLE_DENSITY: i128 = 40;

/// case 值稠密到能查表：（最小值，表长）
fn dense(cases: &[Case]) -> Option<(i64, i64)> {
    if cases.len() < TABLE_MIN {
        return None;
    }
    let lo = cases.iter().map(|c| c.4).min()?;
    let hi = cases.iter().map(|c| c.4).max()?;
    let span = i128::from(hi) - i128::from(lo) + 1;
    (span <= TABLE_MAX && cases.len() as i128 * 100 >= span * TABLE_DENSITY).then_some((lo, span as i64))
}

/// switch 查表（同 LLVM 的跳转表）：`idx = v - lo`，无符号大于 `span - 1` 走 default，否则按 `idx` 查表；表里没有 case 的项是 default。
/// 表项不带实参：带块参数的去向（同一去向同一组实参共用一个）经一个只有一条跳转的跳板块传参（同 LLVM 拆开表的临界边放 phi 拷贝）
#[allow(clippy::too_many_arguments)]
fn table(e: &mut Emit<'_, '_, '_>, op: OpId, from: BlockId, v: ValueId, cases: Vec<Case>, default: Dest, lo: i64, span: i64) {
    let idx = if lo == 0 {
        v
    } else if A64::imm_arith(lo.wrapping_neg()) {
        e.add_imm(v, lo.wrapping_neg())
    } else {
        let k = e.li(lo);
        e.sub(v, k)
    };
    let last = span - 1;
    let rhs = if A64::imm_arith(last) { Err(last) } else { Ok(e.li(last)) };
    // 表体紧跟在比较之后（落空），跳板块再往后
    let body = e.rw().split_block(op);
    let mut pads: Vec<(Dest, BlockId)> = Vec::new();
    let mut pad = |e: &mut Emit<'_, '_, '_>, d: Dest| -> BlockId {
        if d.1.is_empty() {
            return d.0;
        }
        if let Some(&(_, b)) = pads.iter().find(|(x, _)| *x == d) {
            return b;
        }
        let b = e.rw().split_block(op);
        pads.push((d, b));
        b
    };
    // 条件已知在 `[0, m]` 里（`b & 15` 一类）：表补到覆盖整段（多出的项去 default，至多补到原长的两倍），就不用查范围，
    // 直接落进表体（同 LLVM 按已知位省掉界检查）
    let full = if lo <= 0 {
        e.known_max(v).map(|m| i128::from(m) - i128::from(lo) + 1).filter(|&n| n <= 2 * i128::from(span) && n <= TABLE_MAX)
    } else {
        None
    };
    let len = full.map_or(span as usize, |n| (n as usize).max(span as usize));
    let holes = cases.len() < len;
    let hole = if holes { pad(e, default.clone()) } else { default.0 };
    let mut targets = alloc::vec![hole; len];
    for c in cases {
        targets[(c.4 - lo) as usize] = pad(e, (c.2, c.3));
    }
    let end = At::End(from);
    let covered = full.is_some();
    if covered {
        jump(e, from, (body, Vec::new()), end);
    } else {
        let flags = e.cmp_at(idx, rhs, end);
        e.cond_jump(Test::Flags(flags, A64::cc(ICmpPredicate::Ugt)), false, default, (body, Vec::new()), end);
    }
    e.br_table(idx, targets, At::End(body));
    for (d, b) in pads {
        e.jump(d, false, At::End(b));
    }
    e.rw().erase(op);
}


/// `switch`：同公共下降，只在比较之前多试一次查表
struct Switch {
    x: ISelExp,
}

impl<'a> Rule<'a> for Switch {
    type Root = llvm::SwitchOp;
    const BENEFIT: u16 = 2;

    fn rewrite(&self, r: &llvm::SwitchOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let mut e = Emit::new(rw, op, self.x);
        let s = match switch_prepare(&mut e, op, r) {
            Ok(s) => s,
            Err(done) => return done,
        };
        let Some(s) = switch_clusters(&mut e, op, s) else { return true };
        if let Some((lo, span)) = dense(s.cases()) {
            let (from, v, cases, default) = s.into_parts();
            table(&mut e, op, from, v, cases, default, lo, span);
        } else {
            switch_compare(&mut e, op, s);
        }
        true
    }
}

pub(super) fn register(t: &mut RuleTable, x: ISelExp) {
    t.add(Switch { x });
}
