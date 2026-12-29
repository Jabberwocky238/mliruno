//! 选指令前把各种写法的加减溢出检查换成 `llvm.intr.{s,u}{add,sub}.with.overflow`，分层同 LLVM（InstCombine 的
//! `foldICmpWithTruncSignExtendedVal` / `processUGT_ADDCST_ADD`，CodeGenPrepare 的 `combineToUAddWithOverflow` /
//! `combineToUSubWithOverflow`）：
//!
//! 1. [`Fits`]：比较是在问"宽的值 `x` 放不放得回 `n` 位"——截断再扩展、左右移一对、掩码、加偏置再比、右移看高位，归成一样；
//! 2. [`Sign::bits`]：`x` 是两个只用到 `n` 位的值相加减（看值，不看是不是一条扩展），宽的里算不会回绕，放不回去就是
//!    `n` 位的加减溢出；
//! 3. [`Carry`]：同宽的无符号写法，`a + b <u a`、有 `a - b` 时的 `a <u b`。
//!
//! 溢出位放在原来加减的地方，是一个普通的 i1；合进跳转还是物化由选指令定（`behaviors/select/overflow.rs`）。
//! 只给有设标志加减的目标用：riscv 没有标志，原来的写法已是最短。

use crate::consts::CtxBuild;
use alloc::vec::Vec;

use mlircontext::{Attr, AttrData, BlockId, OpId, RegionId, Ty, TypeData, ValueId};
use mlirformat::dialects::llvm::{self, ICmpPredicate};
use mlircontext::{At, Mapping, StaticSingleAssignment};
use mlirformat::{ConstQuery, Dialects, Const};

use super::arith_to_llvm::llvm_struct;
use super::significant::{int_width, Sign};
use super::{positions, Build};

/// 扩展的结果分给几个使用它的块
const COPIES: usize = 4;
/// 找 `a - b` 时最多看 `a` 的几个使用者（用处很多的值上不逐个看，免得平方级）
const USERS: usize = 32;
/// 从使用的块往回找定义块最多几步
const STEPS: usize = 8;

/// 目标有整宽设标志加减的位宽
const fn has_flags(n: u32) -> bool {
    n == 32 || n == 64
}

fn cint(ssa: &StaticSingleAssignment<'_>, v: ValueId) -> Option<i64> {
    ssa.const_int(v).and_then(|k| k.as_i64())
}

/// 同一个值，或相等的常量
fn same(ssa: &StaticSingleAssignment<'_>, a: ValueId, b: ValueId) -> bool {
    a == b || cint(ssa, a).is_some_and(|k| Some(k) == cint(ssa, b) && int_width(ssa, a) == int_width(ssa, b))
}

/// `k` 是 2^n 时的 n
fn log2(k: i64) -> Option<u32> {
    (k > 0 && k.count_ones() == 1).then(|| k.trailing_zeros())
}

/// 加减：两边、是不是减
fn add_sub(ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<(ValueId, ValueId, bool)> {
    let o = ssa.op(op);
    if let Some(x) = o.get::<llvm::AddOp>() {
        return Some((x.lhs, x.rhs, false));
    }
    o.get::<llvm::SubOp>().map(|x| (x.lhs, x.rhs, true))
}

/// "`x` 按 `sign` 读放不放得进 `n` 位"
struct Fits {
    x: ValueId,
    n: u32,
    sign: Sign,
    /// 比较成立表示放得下（否则表示放不下）
    yes: bool,
    /// 只为这个判断直接读 `x` 的 op：换掉以后没有用处，或结果就是 `n` 位的值再扩展（见 `again`）
    probe: Option<OpId>,
    /// `probe` 里算出"低 `n` 位再扩展"的那个值：别处还用就换成对新结果的扩展
    again: Option<ValueId>,
}

impl Fits {
    /// `e` 是 `x` 的低 `n` 位再扩展回来：（n，怎么扩展，直接读 `x` 的 op）。截断再扩展时 `x` 的使用者是一条截断，不算在内
    fn round_trip(ssa: &StaticSingleAssignment<'_>, e: ValueId, x: ValueId) -> Option<(u32, Sign, Option<OpId>)> {
        let w = int_width(ssa, x)?;
        let d = ssa.value(e).defining_op()?;
        let o = ssa.op(d);
        let cut = |t: ValueId| ssa.value(t).defining::<llvm::TruncOp>().filter(|c| c.arg == x).and_then(|_| int_width(ssa, t));
        if let Some(s) = o.get::<llvm::SExtOp>() {
            return Some((cut(s.arg)?, Sign::Signed, None));
        }
        if let Some(z) = o.get::<llvm::ZExtOp>() {
            return Some((cut(z.arg)?, Sign::Unsigned, None));
        }
        if let Some(m) = o.get::<llvm::AndOp>() {
            let k = if m.lhs == x { m.rhs } else if m.rhs == x { m.lhs } else { return None };
            return Some((log2(cint(ssa, k)?.checked_add(1)?)?, Sign::Unsigned, Some(d)));
        }
        let (y, k, sign) = match (o.get::<llvm::AShrOp>(), o.get::<llvm::LShrOp>()) {
            (Some(s), _) => (s.lhs, s.rhs, Sign::Signed),
            (_, Some(s)) => (s.lhs, s.rhs, Sign::Unsigned),
            _ => return None,
        };
        let shl = ssa.value(y).defining_op()?;
        let l = ssa.op(shl).get::<llvm::ShlOp>()?;
        let c = u32::try_from(cint(ssa, k)?).ok().filter(|&c| c > 0 && c < w)?;
        (l.lhs == x && cint(ssa, l.rhs) == Some(i64::from(c)) && ssa.value(y).uses().iter().all(|u| u.op == d)).then_some((w - c, sign, Some(shl)))
    }

    fn of(ssa: &StaticSingleAssignment<'_>, cmp: OpId) -> Option<Self> {
        use ICmpPredicate as P;
        let c = ssa.op(cmp).get::<llvm::ICmpOp>()?;
        int_width(ssa, c.lhs)?;
        if matches!(c.predicate, P::Eq | P::Ne) {
            let yes = c.predicate == P::Eq;
            for (e, x) in [(c.lhs, c.rhs), (c.rhs, c.lhs)] {
                if let Some((n, sign, probe)) = Self::round_trip(ssa, e, x) {
                    return Some(Self { x, n, sign, yes, probe, again: probe.map(|_| e) });
                }
            }
            // `(x >> n) == 0`
            let s = ssa.value(c.lhs).defining::<llvm::LShrOp>().filter(|_| cint(ssa, c.rhs) == Some(0) && ssa.value(c.lhs).uses().len() == 1)?;
            let n = u32::try_from(cint(ssa, s.rhs)?).ok()?;
            return Some(Self { x: s.lhs, n, sign: Sign::Unsigned, yes, probe: ssa.value(c.lhs).defining_op(), again: None });
        }
        // `y <u 2^n`（`y <=u 2^n - 1`）；`y` 是 `x + 2^(n-1)` 时问的是有符号
        let k = cint(ssa, c.rhs)?;
        let (n, yes) = match c.predicate {
            P::Ult => (log2(k)?, true),
            P::Uge => (log2(k)?, false),
            P::Ule => (log2(k.checked_add(1)?)?, true),
            P::Ugt => (log2(k.checked_add(1)?)?, false),
            _ => return None,
        };
        if n > 0
            && let Some(d) = ssa.value(c.lhs).defining_op()
            && let Some(a) = ssa.op(d).get::<llvm::AddOp>()
            && cint(ssa, a.rhs) == Some(1i64 << (n - 1))
            && ssa.value(c.lhs).uses().len() == 1
        {
            return Some(Self { x: a.lhs, n, sign: Sign::Signed, yes, probe: Some(d), again: None });
        }
        Some(Self { x: c.lhs, n, sign: Sign::Unsigned, yes, probe: Some(cmp), again: None })
    }

    /// 宽的加减：两边都只用到 `n` 位，结果除了这个判断只取低 `n` 位（同 LLVM，别的用处要宽的结果）
    fn wide_op(&self, ssa: &StaticSingleAssignment<'_>, cmp: OpId) -> Option<(OpId, ValueId, ValueId, bool)> {
        let w = int_width(ssa, self.x)?;
        if !has_flags(self.n) || w <= self.n {
            return None;
        }
        let op = ssa.value(self.x).defining_op()?;
        let (a, b, sub) = add_sub(ssa, op)?;
        if cint(ssa, a).is_some() && cint(ssa, b).is_some() {
            return None;
        }
        let low = |u: OpId| u == cmp || Some(u) == self.probe || (ssa.op(u).is::<llvm::TruncOp>() && int_width(ssa, ssa.op(u).results()[0]).is_some_and(|m| m <= self.n));
        (self.sign.bits(ssa, a)? <= self.n && self.sign.bits(ssa, b)? <= self.n && ssa.value(self.x).uses().iter().all(|u| low(u.op))).then_some((op, a, b, sub))
    }
}

/// 同宽的无符号写法：比较问的是 `op`（`a + b` 或 `a - b`）的进位 / 借位
struct Carry {
    op: OpId,
    lhs: ValueId,
    rhs: ValueId,
    sub: bool,
    /// 比较成立表示没有进位 / 借位
    not: bool,
}

impl Carry {
    /// `borrow`：减法也合成（见 [`recognize`]）
    fn of(ssa: &StaticSingleAssignment<'_>, cmp: OpId, borrow: bool) -> Option<Self> {
        use ICmpPredicate as P;
        let c = ssa.op(cmp).get::<llvm::ICmpOp>()?;
        // 归成 `l <u r`（`not` 时取反）
        let (l, r, not) = match c.predicate {
            P::Ult => (c.lhs, c.rhs, false),
            P::Uge => (c.lhs, c.rhs, true),
            P::Ugt => (c.rhs, c.lhs, false),
            P::Ule => (c.rhs, c.lhs, true),
            _ => return None,
        };
        if !int_width(ssa, l).is_some_and(has_flags) {
            return None;
        }
        let home = ssa.op(cmp).parent_block();
        // `a + b <u a`（或 `b`）。和没有别的用处时原来的比较更短（同 LLVM `shouldFormOverflowOp`）
        if let Some(op) = ssa.value(l).defining_op()
            && let Some(a) = ssa.op(op).get::<llvm::AddOp>()
            && (same(ssa, a.lhs, r) || same(ssa, a.rhs, r))
            && ssa.op(op).parent_block() == home
            && ssa.value(l).uses().len() > 1
        {
            return Some(Self { op, lhs: a.lhs, rhs: a.rhs, sub: false, not });
        }
        if !borrow {
            return None;
        }
        // `a <u b`，同一块里还算了 `a - b`（常量的写成 `a + (-b)`）
        let var = if cint(ssa, l).is_some() { r } else { l };
        ssa.value(var).uses().iter().take(USERS).map(|u| u.op).find_map(|op| {
            if ssa.op(op).parent_block() != home {
                return None;
            }
            let (x, y, sub) = add_sub(ssa, op)?;
            let hit = same(ssa, x, l) && if sub { same(ssa, y, r) } else { cint(ssa, y).zip(cint(ssa, r)).is_some_and(|(p, q)| q != 0 && p == q.wrapping_neg()) };
            hit.then_some(Self { op, lhs: l, rhs: r, sub: true, not })
        })
    }
}

/// 换了合算：加减 `op`、比较、比较的唯一使用者都在一块。溢出位是一次性的标志，别的块要用、或进与 / 或链就得物化；
/// 原来的比较能在各用处重算（`sink_cmps`）、能进 `ccmp` 链，更便宜
fn local(ssa: &StaticSingleAssignment<'_>, op: OpId, cmp: OpId) -> bool {
    let [u] = ssa.value(ssa.op(cmp).results()[0]).uses() else { return false };
    let (home, user) = (ssa.op(op).parent_block(), ssa.op(u.op));
    ssa.op(cmp).parent_block() == home && user.parent_block() == home && !(user.is::<llvm::AndOp>() || user.is::<llvm::OrOp>() || user.is::<llvm::XOrOp>())
}

/// 建出的溢出加减：结果与溢出位
struct Flagged {
    value: ValueId,
    bit: ValueId,
}

impl Flagged {
    fn build(b: &mut Build<'_, '_>, (lhs, rhs): (ValueId, ValueId), sub: bool, sign: Sign, at: OpId) -> Self {
        let ctx = &b.ssa.ctx().clone();
        let (operand0, operand1, at) = (lhs, rhs, At::Before(at));
        let ty = b.ty(lhs);
        let res = llvm_struct(ctx, &[ty.clone(), Ty::I1]);
        let p = match (sign, sub) {
            (Sign::Signed, false) => b.value(&llvm::SAddWithOverflowOp { operand0, operand1, res, ..Default::default() }, at),
            (Sign::Signed, true) => b.value(&llvm::SSubWithOverflowOp { operand0, operand1, res, ..Default::default() }, at),
            (Sign::Unsigned, false) => b.value(&llvm::UAddWithOverflowOp { operand0, operand1, res, ..Default::default() }, at),
            (Sign::Unsigned, true) => b.value(&llvm::USubWithOverflowOp { operand0, operand1, res, ..Default::default() }, at),
        };
        let h = ty;
        let value = b.value(&llvm::ExtractValueOp { container: p, position: positions(ctx, &[0]), res: h, ..Default::default() }, at);
        let bit = b.value(&llvm::ExtractValueOp { container: p, position: positions(ctx, &[1]), res: Ty::I1, ..Default::default() }, at);
        Self { value, bit }
    }
}

/// 只用到 `n` 位的 `v` 换成 `n` 位的值
fn narrow(b: &mut Build<'_, '_>, v: ValueId, n: u32, sign: Sign, at: OpId) -> ValueId {
    let ctx = &b.ssa.ctx().clone();
    let ty = ctx.int(n);
    let res = ty;
    if let Some(k) = cint(b.ssa, v) {
        return b.value(&llvm::ConstantOp { value: ctx.attr(AttrData::int(i128::from(k), Some(ty))), res, ..Default::default() }, At::Before(at));
    }
    let src = match sign {
        Sign::Signed => b.ssa.value(v).defining::<llvm::SExtOp>().map(|x| x.arg),
        Sign::Unsigned => b.ssa.value(v).defining::<llvm::ZExtOp>().map(|x| x.arg),
    };
    match src.map(|x| (x, int_width(b.ssa, x))) {
        Some((x, Some(m))) if m == n => x,
        Some((x, Some(m))) if m < n => extend(b, x, res, sign, At::Before(at)),
        _ => b.value(&llvm::TruncOp { arg: v, res, ..Default::default() }, At::Before(at)),
    }
}

fn extend(b: &mut Build<'_, '_>, arg: ValueId, res: Ty, sign: Sign, at: At) -> ValueId {
    match sign {
        Sign::Signed => b.value(&llvm::SExtOp { arg, res, ..Default::default() }, at),
        Sign::Unsigned => b.value(&llvm::ZExtOp { arg, res, ..Default::default() }, at),
    }
}

/// 结果没人用的 `op` 连同因此没人用的操作数一起删（只删这里会碰到的纯运算）
fn prune(ssa: &mut StaticSingleAssignment<'_>, op: OpId) {
    let mut work = alloc::vec![op];
    while let Some(o) = work.pop() {
        // 删比较时可能已经连带删了
        if !ssa.op(o).exists() {
            continue;
        }
        let r = ssa.op(o);
        let pure = r.is::<llvm::SExtOp>() || r.is::<llvm::ZExtOp>() || r.is::<llvm::TruncOp>() || r.is::<llvm::ICmpOp>() || r.is::<llvm::AddOp>() || r.is::<llvm::SubOp>() || r.is::<llvm::ShlOp>() || r.is::<llvm::AShrOp>() || r.is::<llvm::LShrOp>() || r.is::<llvm::AndOp>();
        if !pure || r.results().iter().any(|&v| ssa.value(v).has_uses()) {
            continue;
        }
        let from: Vec<OpId> = r.operands().iter().filter_map(|&v| ssa.value(v).defining_op()).collect();
        ssa.op_mut(o).erase();
        for d in from {
            if ssa.op(d).exists() && !work.contains(&d) {
                work.push(d);
            }
        }
    }
}

/// 比较的结果换成溢出位（`not` 时取反）：只给一个 `cond_br` 当条件的，取反就是对调去向
fn deliver(ssa: &mut StaticSingleAssignment<'_>, dialects: &Dialects, cmp: OpId, bit: ValueId, not: bool) {
    let ctx = &ssa.ctx().clone();
    let old = ssa.op(cmp).results()[0];
    if !not {
        ssa.value_mut(old).replace_all_uses(bit);
        return;
    }
    if let [u] = ssa.value(old).uses()
        && let br = u.op
        && let Some(mut c) = ssa.op(br).get::<llvm::CondBrOp>().filter(|c| c.condition == old)
    {
        c.condition = bit;
        core::mem::swap(&mut c.true_dest, &mut c.false_dest);
        core::mem::swap(&mut c.true_dest_operands, &mut c.false_dest_operands);
        c.branch_weights = c.branch_weights.map(|w| match Const::ints_of(ctx, w).as_deref() {
            Some(&[t, f]) => ctx.dense_array(32, &[f, t]),
            _ => w,
        });
        ssa.op_mut(br).update(&c).expect("条件跳转只换条件、对调去向");
        return;
    }
    let mut b = Build::new(ssa, dialects);
    let one = b.value(&llvm::ConstantOp { value: ctx.attr(AttrData::Bool(true)), res: Ty::I1, ..Default::default() }, At::Before(cmp));
    let x = b.value(&llvm::XOrOp { lhs: bit, rhs: one, res: Ty::I1, ..Default::default() }, At::Before(cmp));
    ssa.value_mut(old).replace_all_uses(x);
}

/// 换掉比较 `cmp` 问的那次宽加减；还有人用的扩展记进 `exts`
fn narrow_check(ssa: &mut StaticSingleAssignment<'_>, dialects: &Dialects, cmp: OpId, exts: &mut Vec<OpId>) -> bool {
    let Some(f) = Fits::of(ssa, cmp) else { return false };
    let Some((wide, lhs, rhs, sub)) = f.wide_op(ssa, cmp).filter(|m| local(ssa, m.0, cmp)) else { return false };
    let truncs: Vec<OpId> = ssa.value(f.x).uses().iter().map(|u| u.op).filter(|&u| ssa.op(u).is::<llvm::TruncOp>()).collect();
    let mut b = Build::new(ssa, dialects);
    let sides = (narrow(&mut b, lhs, f.n, f.sign, wide), narrow(&mut b, rhs, f.n, f.sign, wide));
    let new = Flagged::build(&mut b, sides, sub, f.sign, wide);
    if let Some(e) = f.again.filter(|&e| b.ssa.value(e).uses().iter().any(|u| u.op != cmp)) {
        let res = b.ssa.value(e).ty();
        let x = extend(&mut b, new.value, res, f.sign, At::Before(wide));
        exts.extend(b.ssa.value(x).defining_op());
        b.ssa.value_mut(e).replace_uses_if(x, |u| u.op != cmp);
    }
    deliver(b.ssa, dialects, cmp, new.bit, f.yes);
    prune(b.ssa, cmp);
    for t in truncs.into_iter().filter(|&t| b.ssa.op(t).exists()).collect::<Vec<_>>() {
        let r = b.ssa.op(t).results()[0];
        if int_width(b.ssa, r) == Some(f.n) {
            let users: Vec<OpId> = b.ssa.value(r).uses().iter().map(|u| u.op).collect();
            exts.extend(users.into_iter().filter(|&u| b.ssa.op(u).is::<llvm::SExtOp>() || b.ssa.op(u).is::<llvm::ZExtOp>()));
            b.ssa.value_mut(r).replace_all_uses(new.value);
            b.ssa.op_mut(t).erase();
        } else {
            b.ssa.op_mut(t).set_operand(0, new.value);
        }
    }
    prune(b.ssa, wide);
    true
}

/// 换掉同宽的无符号写法
fn carry_check(ssa: &mut StaticSingleAssignment<'_>, dialects: &Dialects, cmp: OpId, borrow: bool) {
    let Some(c) = Carry::of(ssa, cmp, borrow).filter(|c| local(ssa, c.op, cmp)) else { return };
    // 两边在比较处、在加减处都有定义：放在先出现的那个
    let at = if ssa.op(c.op).is_before(cmp) { c.op } else { cmp };
    let new = Flagged::build(&mut Build::new(ssa, dialects), (c.lhs, c.rhs), c.sub, Sign::Unsigned, at);
    deliver(ssa, dialects, cmp, new.bit, c.not);
    let r = ssa.op(c.op).results()[0];
    ssa.value_mut(r).replace_all_uses(new.value);
    prune(ssa, cmp);
    prune(ssa, c.op);
}

/// 从 `u` 沿唯一前驱往回走几步到得了 `home`：中间没有汇合，`u` 不比 `home` 执行得多
fn follows(ssa: &StaticSingleAssignment<'_>, home: BlockId, mut u: BlockId) -> bool {
    for _ in 0..STEPS {
        let [p] = ssa.block(u).preds() else { return false };
        match ssa.op(p.op).parent_block() {
            Some(b) if b == home => return true,
            Some(b) => u = b,
            None => return false,
        }
    }
    false
}

/// 扩展 `e` 的结果只在后面少数几个块里用（多半是冷出口存 64 位的值）：挪到那几个块里各算一份，主路上不算
fn sink(ssa: &mut StaticSingleAssignment<'_>, e: OpId) {
    let Some(home) = ssa.op(e).parent_block() else { return };
    let v = ssa.op(e).results()[0];
    let mut blocks: Vec<BlockId> = Vec::new();
    for u in ssa.value(v).uses() {
        let Some(b) = ssa.op(u.op).parent_block() else { return };
        if !blocks.contains(&b) {
            if blocks.len() == COPIES {
                return;
            }
            blocks.push(b);
        }
    }
    if !blocks.iter().all(|&b| b != home && follows(ssa, home, b)) {
        return;
    }
    for b in blocks {
        let c = ssa.op_mut(e).clone_op(&mut Mapping::new());
        ssa.op_mut(c).insert(At::Start(b));
        let x = ssa.op(c).results()[0];
        let here: Vec<OpId> = ssa.value(v).uses().iter().map(|u| u.op).filter(|&u| ssa.op(u).parent_block() == Some(b)).collect();
        ssa.value_mut(v).replace_uses_if(x, |u| here.contains(&u.op));
    }
    ssa.op_mut(e).erase();
}

/// `region` 里的都换掉。`borrow`：同宽的 `a <u b` 与 `a - b` 也合成（同 LLVM `shouldFormOverflowOp`：x86 合，aarch64 不合）
pub(super) fn recognize(ssa: &mut StaticSingleAssignment<'_>, dialects: &Dialects, region: RegionId, borrow: bool) {
    let blocks = ssa.region(region).blocks().to_vec();
    let cmps: Vec<OpId> = blocks.iter().flat_map(|&b| ssa.block(b).ops().filter(|&o| ssa.op(o).is::<llvm::ICmpOp>()).collect::<Vec<_>>()).collect();
    let mut exts = Vec::new();
    for c in cmps {
        if ssa.op(c).exists() && !narrow_check(ssa, dialects, c, &mut exts) {
            carry_check(ssa, dialects, c, borrow);
        }
    }
    // 后面的都换完以后，前面的扩展才只剩冷出口在用
    for e in exts {
        if !ssa.op(e).exists() {
            continue;
        }
        if ssa.value(ssa.op(e).results()[0]).has_uses() {
            sink(ssa, e);
        } else {
            ssa.op_mut(e).erase();
        }
    }
}
