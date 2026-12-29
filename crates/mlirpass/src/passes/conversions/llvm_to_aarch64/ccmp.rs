//! 条件是整数比较的与 / 或、只给 `cond_br` 用：`cmp` + `ccmp` 链直接给标志，中间的 `i1` 不物化（同 LLVM AArch64 的
//! conjunction tree）。
//!
//! `cond_br` 的规则（优先级高于公共的条件跳转）出链再跳；链上的比较、`and` / `or` / 短路 `select` 先不转换
//! （[`RuleTable::defer`]），出完链由 [`erase_chain`] 删。公共规则照 LLVM 拆成两次跳转的（[`split_root`]）不归这里。

use mlirformat::Const;
use crate::behaviors::{branch, from_read, icmp, in_logic_tree, int_compare, int_cond, logic_of, pass_args, split_root, AnyExt, HighBits, Test, cond_branch_condition};
use mlircontext::{OpId, Ty, TypeData, ValueId, Context};
use mlirformat::dialects::llvm;
use mlirformat::dialects::llvm::ICmpPredicate;

use crate::behaviors::{ISel as _, IntCmp};
use super::emit::{Class, Emit};
use crate::{Rewriter, Rule, RuleTable};

/// 公共选指令辅助函数的目标参数
type A64<'r, 's, 'a> = Emit<'r, 's, 'a>;

/// 放在通用寄存器里的整数 / 指针的位宽
fn width(ctx: &Context, t: Ty) -> Option<u32> {
    Class::of(ctx, t).and_then(Class::width)
}

/// 条件链的叶子：只用一次的 32 / 64 位整数比较；或 8 / 16 位的 eq / ne / 无符号比较，左边是读出的值（[`from_read`]：
/// `ldrb` / `ldrh` 已零扩展）、右边是常量——零扩展后按 32 位比与按位宽比结果相同（同 LLVM 对 `ldrb` 出的字节
/// `cmp w8, #34; ccmp w8, w9, …`；deflate compress_inner 的"读出的字节 与 64 位条件"之与原来进不了链、也拆不了，退成
/// cset + and + cbz）
fn chain_leaf(rw: &Rewriter<'_, '_>, v: ValueId) -> Option<IntCmp> {
    let ctx = rw.ctx();
    use ICmpPredicate as P;
    let ssa = rw.ssa();
    if ssa.value(v).uses().len() != 1 {
        return None;
    }
    let c = int_compare(ssa, ssa.value(v).defining_op()?)?;
    match width(ctx, ssa.value(c.lhs).ty()) {
        Some(32 | 64) => Some(c),
        Some(w @ (8 | 16)) => (matches!(c.predicate, P::Eq | P::Ne | P::Ult | P::Ule | P::Ugt | P::Uge)
            && AnyExt::anyext(w)
            && from_read::<A64>(rw, c.lhs)
            && mlirformat::ConstQuery::const_int(ssa, c.rhs).is_some())
        .then_some(c),
        _ => None,
    }
}

/// `v` 是条件链（节点只给上一层用，每层至少一边是叶子，最多 `depth` 层）：要几条条件比较
fn chain_len(rw: &Rewriter<'_, '_>, v: ValueId, depth: u32) -> Option<u32> {
    let (_, x, y) = logic_of::<A64>(rw, v)?;
    let leaf = |u: ValueId| chain_leaf(rw, u).is_some();
    let t = if leaf(y) { x } else if leaf(x) { y } else { return None };
    if leaf(t) {
        return Some(1);
    }
    if depth <= 1 || rw.ssa().value(t).uses().len() != 1 {
        return None;
    }
    Some(chain_len(rw, t, depth - 1)? + 1)
}

/// `v` 是只给 `cond_br` 当条件的条件链的根（同 LLVM AArch64 的 conjunction tree：`cmp` + `ccmp` 链直接给标志，中间的
/// `i1` 不物化）
fn chain_root(rw: &Rewriter<'_, '_>, v: ValueId) -> bool {
    let ssa = rw.ssa();
    let [u] = ssa.value(v).uses() else { return false };
    let o = ssa.op(u.op);
    cond_branch_condition(ssa, u.op) == Some(v) && o.operands().iter().filter(|&&x| x == v).count() == 1 && chain_len(rw, v, 3).is_some()
}

/// 条件链出指令：第一个叶子 `cmp`，之后每个叶子一条 `ccmp`（与：前面成立才比，不成立时让它不成立；或：前面不成立才比，
/// 成立时让它成立）；给（标志, 条件码）
fn emit_chain(ctx: &Context, e: &mut Emit<'_, '_, '_>, v: ValueId) -> Option<(ValueId, u8)> {
    if let Some(c) = chain_leaf(e.rw(), v) {
        return icmp(ctx, e, &c);
    }
    let (and, x, y) = logic_of::<A64>(e.rw(), v)?;
    let (t, l) = if chain_leaf(e.rw(), y).is_some() { (x, y) } else { (y, x) };
    let (flags, c) = emit_chain(ctx, e, t)?;
    let lc = chain_leaf(e.rw(), l)?;
    let w = width(ctx, e.rw().ssa().value(lc.lhs).ty())?;
    let mut a = e.get(lc.lhs)?;
    // 窄叶子（[`chain_leaf`]）：零扩展到 32 位比（读出时多半已零扩展，否则补一条），常量按位宽截断
    let narrow = w < 32;
    if narrow && !e.known_bits(a).zero_extended(w) {
        a = e.zext(a, w);
    }
    let cond = int_cond::<A64>(lc.predicate, if narrow { 32 } else { w });
    let b = match e.const_int(ctx, lc.rhs) {
        Some(k) if narrow => Ok(k & ((1i64 << w) - 1)),
        Some(k) => Ok(k),
        None => Err(e.get(lc.rhs)?),
    };
    let f = e.ccmp(a, b, w == 64, flags, if and { c } else { c ^ 1 }, cond, !and)?;
    Some((f, cond))
}

/// 条件链出完指令后删掉（节点、叶子都没人用了）
fn erase_chain(e: &mut Emit<'_, '_, '_>, v: ValueId) {
    // 同一个叶子可能在链里出现两次（多处使用的叶子，[`chain_leaf`]）：第一次走到时已经删了
    if !e.rw().ssa().value(v).exists() {
        return;
    }
    let Some(d) = e.rw().ssa().value(v).defining_op() else { return };
    let ssa = e.rw().ssa();
    if ssa.op(d).results().iter().any(|&r| ssa.value(r).has_uses()) {
        return;
    }
    let kids = logic_of::<A64>(e.rw(), v).map(|(_, x, y)| [x, y]);
    let leaf = int_compare(e.rw().ssa(), d).is_some();
    if kids.is_none() && !leaf {
        return;
    }
    e.rw().erase(d);
    for k in kids.into_iter().flatten() {
        erase_chain(e, k);
    }
}

/// `op`（比较或链节点）在某条 `cmp` + `ccmp` 链里：留给链根的 `cond_br`
fn in_chain(rw: &Rewriter<'_, '_>, op: OpId) -> bool {
    in_logic_tree::<A64>(rw, op, chain_root)
}

/// `cond_br`：条件是链根时出链再跳；否则（含拆成两次跳转的）交给公共规则
struct CcmpChain;

impl<'a> Rule<'a> for CcmpChain {
    type Root = llvm::CondBrOp;
    const BENEFIT: u16 = 2;

    fn rewrite(&self, r: &llvm::CondBrOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let Some(from) = rw.ssa().op(op).parent_block() else { return false };
        if split_root::<A64>(rw, r.condition).is_some() || !chain_root(rw, r.condition) {
            return false;
        }
        let mut e = Emit::new(rw, op);
        let Some((flags, cond)) = emit_chain(ctx, &mut e, r.condition) else { return false };
        // 块参数的拷贝不改标志，可以放在比较之后
        let (Some(ta), Some(fa)) = (pass_args(ctx, &mut e, &r.true_dest_operands), pass_args(ctx, &mut e, &r.false_dest_operands)) else { return false };
        let weights = r.branch_weights.as_ref().and_then(|a| Const::ints_of(ctx, *a)).and_then(|v| (v.len() == 2).then(|| (v[0], v[1])));
        branch(ctx, &mut e, op, from, Test::Flags(flags, cond), (r.true_dest, ta), (r.false_dest, fa), weights);
        erase_chain(&mut e, r.condition);
        true
    }
}

pub(super) fn register(t: &mut RuleTable) {
    t.add(CcmpChain);
    t.defer::<llvm::AndOp>(|op, rw| in_chain(rw, op));
    t.defer::<llvm::OrOp>(|op, rw| in_chain(rw, op));
    t.defer::<llvm::SelectOp>(|op, rw| in_chain(rw, op));
    t.defer::<llvm::ICmpOp>(|op, rw| in_chain(rw, op));
}
