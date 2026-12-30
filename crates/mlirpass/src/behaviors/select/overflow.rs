//! 带溢出标志的加减（`llvm.intr.{s,u}{add,sub}.with.overflow`，32 / 64 位）：目标有设标志的加减（[`ISel::arith_flags`]）时
//! 一条指令同时给结果与标志。溢出位只给一个条件跳转用时合进跳转（aarch64 `adds` + `b.vs`、x86 `add` + `jo`），否则物化成 0 / 1。

use mlirformat::Const;
use alloc::vec::Vec;

use mlircontext::{OpId, ValueId, Context};
use mlircontext::StaticSingleAssignment;
use mlirformat::dialects::llvm;

use super::{branch, cond_branch_condition, pass_args, value_width, ISel, ISelTarget, Select, SelectRule, Test};
use crate::{Rewriter, RuleTable};

/// 一次带溢出标志的加减
#[derive(Debug, Clone, Copy)]
struct Overflow {
    lhs: ValueId,
    rhs: ValueId,
    sub: bool,
    signed: bool,
}

/// `op` 是带溢出标志的加减时的内容（按类型列表查）
fn overflow_of(ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<Overflow> {
    let o = ssa.op(op);
    let (lhs, rhs, sub, signed) = if let Some(x) = o.get::<llvm::SAddWithOverflowOp>() {
        (x.operand0, x.operand1, false, true)
    } else if let Some(x) = o.get::<llvm::SSubWithOverflowOp>() {
        (x.operand0, x.operand1, true, true)
    } else if let Some(x) = o.get::<llvm::UAddWithOverflowOp>() {
        (x.operand0, x.operand1, false, false)
    } else if let Some(x) = o.get::<llvm::USubWithOverflowOp>() {
        (x.operand0, x.operand1, true, false)
    } else {
        return None;
    };
    Some(Overflow { lhs, rhs, sub, signed })
}

/// 结果只给 `extractvalue` 用时，取结果的与取溢出位的
struct Fields {
    values: Vec<OpId>,
    bits: Vec<OpId>,
}

impl Fields {
    fn of(ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<Self> {
        let ctx = ssa.ctx();
        let mut f = Self { values: Vec::new(), bits: Vec::new() };
        for u in ssa.value(ssa.op(op).results()[0]).uses() {
            match Const::ints_of(ctx, ssa.op(u.op).get::<llvm::ExtractValueOp>()?.position)?[..] {
                [0] => f.values.push(u.op),
                [1] => f.bits.push(u.op),
                _ => return None,
            }
        }
        Some(f)
    }

    /// 溢出位只当同一块里一个条件跳转的条件时：那个跳转，与能不能把整个运算推迟到跳转跟前（[`late`]）
    fn branch(&self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<(OpId, bool)> {
        let [bit] = self.bits[..] else { return None };
        let v = ssa.op(bit).results()[0];
        let [u] = ssa.value(v).uses() else { return None };
        let home = ssa.op(op).parent_block();
        (cond_branch_condition(ssa, u.op) == Some(v) && ssa.op(u.op).parent_block() == home).then(|| (u.op, self.values.iter().all(|&x| late(ssa, x, u.op))))
    }
}

/// `x` 的结果在跳转 `br` 之前没有真正的用处：在本块里只给 `br` 当块参数，或先扩展 / 截断（不改标志，能跟着挪到加减之后）再这样用
fn late(ssa: &StaticSingleAssignment<'_>, x: OpId, br: OpId) -> bool {
    let home = ssa.op(br).parent_block();
    ssa.value(ssa.op(x).results()[0]).uses().iter().all(|w| {
        let o = ssa.op(w.op);
        w.op == br || o.parent_block() != home || ((o.is::<llvm::SExtOp>() || o.is::<llvm::ZExtOp>() || o.is::<llvm::TruncOp>()) && late(ssa, w.op, br))
    })
}

/// 本块里 `x` 的使用者（连同使用者的使用者，不算 `br`）按次序挪到 `br` 之前
fn follow(e: &mut Rewriter<'_, '_>, x: OpId, br: OpId) {
    let ssa = e.ssa();
    let home = ssa.op(br).parent_block();
    let mut users: Vec<OpId> = Vec::new();
    for w in ssa.op(x).results().iter().flat_map(|&r| ssa.value(r).uses()) {
        if w.op != br && ssa.op(w.op).parent_block() == home && !users.contains(&w.op) {
            users.push(w.op);
        }
    }
    for u in users {
        e.move_before(u, br);
        follow(e, u, br);
    }
}

/// 出指令：结果、标志、溢出的条件码；这个目标或宽度不支持时 `None`（不出指令）
fn emit<'s, 'a: 's, E: ISel<'s, 'a>>(ctx: &Context, e: &mut E, o: Overflow) -> Option<(ValueId, E::Flags, u8)> {
    let cc = E::overflow_cc(o.signed, o.sub)?;
    let w = value_width(ctx, e, o.lhs).filter(|&w| w == 32 || w == E::XLEN)?;
    let (a, b) = if !o.sub && e.const_int(ctx, o.lhs).is_some() { (o.rhs, o.lhs) } else { (o.lhs, o.rhs) };
    let k = e.const_int(ctx, b).filter(|&k| E::imm_flags(k, o.signed));
    let a = e.get(a)?;
    let b = match k {
        Some(k) => Err(k),
        None => Ok(e.get(b)?),
    };
    let (v, f) = if w == 32 { e.w32().arith_flags(a, b, o.sub) } else { e.arith_flags(a, b, o.sub) }?;
    Some((v, f, cc))
}

/// 条件是同一块里带溢出标志的加减的溢出位：加减在跳转跟前出，按它的标志跳
pub(super) fn select_branch<'s, 'a: 's, E: ISel<'s, 'a>>(ctx: &Context, e: &mut E, op: OpId, r: &llvm::CondBrOp) -> bool {
    let ssa = e.ir();
    let Some(bit) = ssa.value(r.condition).defining_op() else { return false };
    let Some(src) = ssa.op(bit).get::<llvm::ExtractValueOp>().and_then(|x| ssa.value(x.container).defining_op()) else { return false };
    let Some(o) = overflow_of(ssa, src) else { return false };
    // 推不推迟在加减那里已定（不推迟的取值都换掉了）；读结果的扩展这时已转换，不能重判
    let Some(fields) = Fields::of(ssa, src).filter(|f| f.branch(ssa, src).is_some_and(|(b, _)| b == op)) else { return false };
    let Some(from) = ssa.op(op).parent_block() else { return false };
    let Some((v, flags, cc)) = emit(ctx, e, o) else { return false };
    // 块参数的拷贝不改标志
    let (Some(ta), Some(fa)) = (pass_args(ctx, e, &r.true_dest_operands), pass_args(ctx, e, &r.false_dest_operands)) else { return false };
    for x in fields.values {
        // 同一块里的取值与读它的扩展（已转换）挪到加减之后
        if e.ir().op(x).parent_block() == Some(from) {
            e.rw().move_before(x, op);
            follow(e.rw(), x, op);
        }
        e.replace(x, &[v]);
    }
    let weights = r.branch_weights.as_ref().and_then(|a| Const::ints_of(ctx, *a)).and_then(|v| (v.len() == 2).then(|| (v[0], v[1])));
    branch(ctx, e, op, from, Test::Flags(flags, cc), (r.true_dest, ta), (r.false_dest, fa), weights);
    e.rw().erase(bit);
    e.rw().erase(src);
    true
}

/// 不能推迟到跳转跟前的：结果在原处算好。溢出位给同一块的跳转用时，跳转处再算一次只取标志（一条，比物化再判两条短）；
/// 否则在原处物化成 0 / 1
fn select<'s, 'a: 's, E: ISel<'s, 'a>>(ctx: &Context, e: &mut E, op: OpId) -> bool {
    let Some(o) = overflow_of(e.ir(), op) else { return false };
    let Some(fields) = Fields::of(e.ir(), op) else { return false };
    let again = match fields.branch(e.ir(), op) {
        Some((_, true)) => return false,
        Some((_, false)) => true,
        None => false,
    };
    let Some((v, flags, cc)) = emit(ctx, e, o) else { return false };
    if again {
        for x in fields.values {
            e.replace(x, &[v]);
        }
        return true;
    }
    if !fields.bits.is_empty() {
        let bit = e.setcc(flags, cc);
        for x in fields.bits {
            e.replace(x, &[bit]);
        }
    }
    for x in fields.values {
        e.replace(x, &[v]);
    }
    e.rw().erase(op);
    true
}

impl<'a> Select<'a> for llvm::SAddWithOverflowOp {
    fn select<'s, E: ISel<'s, 'a>>(&self, op: OpId, e: &mut E) -> bool
    where
        'a: 's,
    {
        let ctx = &e.ir().ctx().clone();
        select(ctx, e, op)
    }
}

impl<'a> Select<'a> for llvm::SSubWithOverflowOp {
    fn select<'s, E: ISel<'s, 'a>>(&self, op: OpId, e: &mut E) -> bool
    where
        'a: 's,
    {
        let ctx = &e.ir().ctx().clone();
        select(ctx, e, op)
    }
}

impl<'a> Select<'a> for llvm::UAddWithOverflowOp {
    fn select<'s, E: ISel<'s, 'a>>(&self, op: OpId, e: &mut E) -> bool
    where
        'a: 's,
    {
        let ctx = &e.ir().ctx().clone();
        select(ctx, e, op)
    }
}

impl<'a> Select<'a> for llvm::USubWithOverflowOp {
    fn select<'s, E: ISel<'s, 'a>>(&self, op: OpId, e: &mut E) -> bool
    where
        'a: 's,
    {
        let ctx = &e.ir().ctx().clone();
        select(ctx, e, op)
    }
}

/// 登记本文件的规则（有 [`ISel::arith_flags`] 的目标）
pub(crate) fn register<T: ISelTarget>(t: &mut RuleTable, target: T) {
    t.add(SelectRule::<T, llvm::SAddWithOverflowOp>::new(target)).add(SelectRule::<T, llvm::SSubWithOverflowOp>::new(target));
    t.add(SelectRule::<T, llvm::UAddWithOverflowOp>::new(target)).add(SelectRule::<T, llvm::USubWithOverflowOp>::new(target));
}
