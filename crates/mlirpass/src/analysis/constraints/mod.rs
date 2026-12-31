//! 线性约束分析：把支配处成立的比较写成线性不等式，用消元判断另一个比较是不是一定成立 / 不成立（[`decide_by_constraints`]）。

use crate::consts::CtxBuild;
use alloc::collections::BTreeMap;
use alloc::vec::Vec;

use mlircontext::{BlockId, DominatorTree, OpId, ValueId, TypeData};
use mlirformat::dialects::llvm::{self, ICmpPredicate};
use mlircontext::StaticSingleAssignment;
use mlirformat::{ConstQuery, ApInt};

use super::IntRanges;

/// 值分解的深度上限
const DEPTH: usize = 4;

/// 消元时不等式条数上限（超过就放弃这次证明）
const MAX_ROWS: usize = 400;

/// 变量：SSA 值
type Var = ValueId;

/// 函数体的支配树，IR 经它的 `ir()` 读
type Dom<'s, 'a> = DominatorTree<&'s mut StaticSingleAssignment<'a>>;

/// 线性式 `Σ coef·var + k`
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Lin {
    coef: BTreeMap<Var, i128>,
    k: i128,
}

impl Lin {
    fn konst(k: i128) -> Self {
        Self { coef: BTreeMap::new(), k }
    }

    fn var(v: Var) -> Self {
        let mut coef = BTreeMap::new();
        coef.insert(v, 1);
        Self { coef, k: 0 }
    }

    fn add(&self, o: &Lin, s: i128) -> Lin {
        let mut r = self.clone();
        for (&v, &c) in &o.coef {
            let e = r.coef.entry(v).or_insert(0);
            *e += s * c;
            if *e == 0 {
                r.coef.remove(&v);
            }
        }
        r.k += s * o.k;
        r
    }

    fn scale(&self, s: i128) -> Lin {
        Lin { coef: self.coef.iter().map(|(&v, &c)| (v, c * s)).collect(), k: self.k * s }
    }
}

/// 不等式 `lin ≤ 0`
type Row = Lin;

/// 一个值的分解：线性式、成立的前提（每条都要 `≥ 0`）、附带的事实（`≤ 0`）
#[derive(Default)]
struct Decomp {
    lin: Lin,
    needs: Vec<Lin>,
    facts: Vec<Row>,
    /// 带前提的事实：（事实 `≤ 0`，前提 `≥ 0`）——前提在用处证得出才加（不回绕时 add x, c 的下界、a ≥ C 时 usub.sat 的上界）
    cond: Vec<(Row, Lin)>,
}

/// select 是无符号 min（`Some(true)`）/ max（`Some(false)`）的形状（cmp::min / max）
fn umin_umax(ssa: &StaticSingleAssignment<'_>, sel: &llvm::SelectOp) -> Option<bool> {
    let c = ssa.value(sel.condition).defining::<llvm::ICmpOp>()?;
    let (p, q) = (c.lhs, c.rhs);
    let same = sel.true_value == p && sel.false_value == q;
    let swapped = sel.true_value == q && sel.false_value == p;
    match c.predicate {
        ICmpPredicate::Ult | ICmpPredicate::Ule if same => Some(true),
        ICmpPredicate::Ugt | ICmpPredicate::Uge if swapped => Some(true),
        ICmpPredicate::Ugt | ICmpPredicate::Uge if same => Some(false),
        ICmpPredicate::Ult | ICmpPredicate::Ule if swapped => Some(false),
        _ => None,
    }
}

fn decompose(ssa: &StaticSingleAssignment<'_>, v: ValueId, depth: usize) -> Decomp {
    let ctx = ssa.ctx();
    let plain = || Decomp { lin: Lin::var(v), ..Default::default() };
    if let Some(c) = ssa.const_u64(v) {
        return Decomp { lin: Lin::konst(i128::from(c)), ..Default::default() };
    }
    if depth == 0 {
        return plain();
    }
    let Some(d) = ssa.value(v).defining_op() else { return plain() };
    let op = ssa.op(d);
    // 无符号 min / max 形状的 select（cmp::min / max）：v ≤ p、v ≤ q（umin）或 v ≥ p、v ≥ q（umax）。deflate find_match 的
    // `max_match_len = min(258, x)`
    if let Some(sel) = op.get::<llvm::SelectOp>()
        && let Some(c) = ssa.value(sel.condition).defining::<llvm::ICmpOp>()
    {
        let (p, q) = (c.lhs, c.rhs);
        if let Some(min) = umin_umax(ssa, &sel) {
            let me = Lin::var(v);
            let mut facts: Vec<Row> = Vec::new();
            for x in [p, q] {
                // 分解带前提（不回绕等）的不用它的线性式：前提这里没人证，退回变量本身
                let d = decompose(ssa, x, depth - 1);
                let lx = if d.needs.is_empty() && d.cond.is_empty() {
                    facts.extend(d.facts);
                    d.lin
                } else {
                    Lin::var(x)
                };
                facts.push(if min { me.add(&lx, -1) } else { lx.add(&me, -1) });
            }
            return Decomp { lin: me, facts, ..Default::default() };
        }
    }
    if let Some(z) = op.get::<llvm::ZExtOp>() {
        return decompose(ssa, z.arg, depth - 1);
    }
    if let Some(s) = op.get::<llvm::LShrOp>() {
        if let Some(k) = ssa.const_u64(s.rhs).filter(|&k| k < 62) {
            let x = decompose(ssa, s.lhs, depth - 1);
            let p = 1i128 << k;
            let h = Lin::var(v);
            // 2^k·h - x ≤ 0，x - 2^k·h - (2^k - 1) ≤ 0
            let mut facts = x.facts;
            facts.push(h.scale(p).add(&x.lin, -1));
            facts.push(x.lin.add(&h.scale(p), -1).add(&Lin::konst(p - 1), -1));
            return Decomp { lin: h, needs: x.needs, facts, cond: x.cond };
        }
        return plain();
    }
    if let Some(a) = op.get::<llvm::AddOp>() {
        // add x, c（c 是负数，按位宽解释成有符号）
        let neg = |w: ValueId| -> Option<i128> {
            let d = ssa.value(w).defining_op()?;
            let c = ssa.op(d).get::<llvm::ConstantOp>()?;
            let n = ApInt::of_attr(ctx, c.value, ctx.int(128)).map(mlirformat::ApInt::signed)?;
            (n < 0).then_some(n)
        };
        for (x, c) in [(a.lhs, a.rhs), (a.rhs, a.lhs)] {
            if let Some(n) = neg(c) {
                let dx = decompose(ssa, x, depth - 1);
                let lin = dx.lin.add(&Lin::konst(n), 1);
                let mut needs = dx.needs;
                needs.push(lin.clone());
                return Decomp { lin, needs, facts: dx.facts, cond: dx.cond };
            }
        }
        // add (add z, -c), y——同宽的两次加法按模 2^w 就是 z - c + y，
        // 中间的 z - c 回绕不回绕不要紧，只要整个和在 [0, 2^w - 1] 里（两条前提）就等于 v。deflate find_match 的
        // `probe_pos + match_len - 1` 被重排成 (probe_pos - 1) + match_len：probe_pos = next & 0x7fff 可能是 0，原来要先证
        // probe_pos ≥ 1、证不出就只当变量，读 dict 的越界检查（< 0x8102）留在每次探测里（LLVM 由 len - 1 < 258 证掉）
        for (x, y) in [(a.lhs, a.rhs), (a.rhs, a.lhs)] {
            let Some(inner) = ssa.value(x).defining::<llvm::AddOp>() else { continue };
            let Some(w) = ctx.scalar_int_width(ssa.value(v).ty()).filter(|&w| w <= 64) else { break };
            let Some((z, n)) = [(inner.lhs, inner.rhs), (inner.rhs, inner.lhs)].into_iter().find_map(|(z, c)| neg(c).map(|n| (z, n))) else { continue };
            let (dz, dy) = (decompose(ssa, z, depth - 1), decompose(ssa, y, depth - 1));
            if !dz.needs.is_empty() || !dy.needs.is_empty() {
                continue;
            }
            let lin = dz.lin.add(&Lin::konst(n), 1).add(&dy.lin, 1);
            let needs = alloc::vec![lin.clone(), Lin::konst((1i128 << w) - 1).add(&lin, -1)];
            let mut facts = dz.facts;
            facts.extend(dy.facts);
            let mut cond = dz.cond;
            cond.extend(dy.cond);
            return Decomp { lin, needs, facts, cond };
        }
        // add x, y（含正常数）：v ≤ x + y；不回绕（x + y ≤ 2^w - 1 证得出）时还有 v ≥ x + y
        let (dx, dy) = (decompose(ssa, a.lhs, depth - 1), decompose(ssa, a.rhs, depth - 1));
        let sum = dx.lin.add(&dy.lin, 1);
        let mut d = no_wrap(ssa, v, sum.clone(), [dx, dy]);
        if let Some(w) = ctx.scalar_int_width(ssa.value(v).ty()).filter(|&w| w <= 64)
            && d.needs.is_empty()
            && d.facts.last().is_some_and(|f| *f == Lin::var(v).add(&sum, -1))
        {
            let max = Lin::konst((1i128 << w) - 1);
            d.cond.push((sum.add(&Lin::var(v), -1), max.add(&sum, -1)));
        }
        return d;
    }
    // shl x, k：v ≤ 2^k·x；mul x, c（c ≥ 0 常量）：v ≤ c·x
    if let Some(s) = op.get::<llvm::ShlOp>() {
        if let Some(k) = ssa.const_u64(s.rhs).filter(|&k| k < 40) {
            let dx = decompose(ssa, s.lhs, depth - 1);
            let lin = dx.lin.scale(1i128 << k);
            return no_wrap(ssa, v, lin, [dx, Decomp { lin: Lin::konst(0), ..Default::default() }]);
        }
        return plain();
    }
    if let Some(m) = op.get::<llvm::MulOp>() {
        for (x, c) in [(m.lhs, m.rhs), (m.rhs, m.lhs)] {
            if let Some(k) = ssa.const_u64(c).filter(|&k| k < 1 << 40) {
                let dx = decompose(ssa, x, depth - 1);
                let lin = dx.lin.scale(i128::from(k));
                return no_wrap(ssa, v, lin, [dx, Decomp { lin: Lin::konst(0), ..Default::default() }]);
            }
        }
        return plain();
    }
    if let Some(s) = op.get::<llvm::SubOp>() {
        let (dx, dy) = (decompose(ssa, s.lhs, depth - 1), decompose(ssa, s.rhs, depth - 1));
        let lin = dx.lin.add(&dy.lin, -1);
        let mut needs = dx.needs;
        needs.extend(dy.needs);
        needs.push(lin.clone());
        let mut facts = dx.facts;
        facts.extend(dy.facts);
        let mut cond = dx.cond;
        cond.extend(dy.cond);
        return Decomp { lin, needs, facts, cond };
    }
    // usub.sat a, C（C 常量）：s 是变量，总有 s ≤ a、s ≥ a - C、s ≤ 2^w - 1 - C；a ≥ C 时 s ≤ a - C（base64 的
    // `while i <= len.saturating_sub(26)`：由此证出 i + 26 不回绕、i + 26 ≤ len，两处切片检查折掉）
    if let Some(u) = op.get::<llvm::USubSat>()
        && let Some(c) = ssa.const_u64(u.b)
        && let Some(w) = ctx.scalar_int_width(ssa.value(v).ty()).filter(|&w| w <= 64)
    {
        let da = decompose(ssa, u.a, depth - 1);
        if !da.needs.is_empty() {
            return plain();
        }
        let me = Lin::var(v);
        let c = i128::from(c);
        let ac = da.lin.add(&Lin::konst(c), -1);
        let mut facts = da.facts;
        facts.push(me.add(&da.lin, -1));
        facts.push(ac.add(&me, -1));
        facts.push(me.add(&Lin::konst((1i128 << w) - 1 - c), -1));
        let mut cond = da.cond;
        cond.push((me.add(&ac, -1), ac.clone()));
        return Decomp { lin: me, needs: Vec::new(), facts, cond };
    }
    plain()
}

/// `v` 的值是 `lin` 按位宽回绕后的结果：无符号下回绕只会变小，所以 `v ≤ lin` 总成立，记成事实；`v` 本身仍是变量
/// （不需要证不回绕，不会因为证不出而丢掉原来能用的事实）
fn no_wrap(_: &StaticSingleAssignment<'_>, v: ValueId, lin: Lin, parts: [Decomp; 2]) -> Decomp {
    let [a, b] = parts;
    let me = Lin::var(v);
    // 子式自己带前提（如 add x, -c 要 x ≥ c）时这条事实不一定成立：不加（与原来一样只当变量，不引入新前提）
    if !a.needs.is_empty() || !b.needs.is_empty() {
        return Decomp { lin: me, ..Default::default() };
    }
    let mut facts = a.facts;
    facts.extend(b.facts);
    facts.push(me.add(&lin, -1));
    let mut cond = a.cond;
    cond.extend(b.cond);
    Decomp { lin: me, needs: Vec::new(), facts, cond }
}

fn gcd(a: i128, b: i128) -> i128 {
    let (mut a, mut b) = (a.abs(), b.abs());
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

/// 整数收紧：系数除以最大公约数，常数向上取整
fn tighten(mut r: Row) -> Row {
    let g = r.coef.values().fold(0i128, |g, &c| gcd(g, c));
    if g > 1 {
        for c in r.coef.values_mut() {
            *c /= g;
        }
        r.k = r.k.div_euclid(g) + i128::from(r.k.rem_euclid(g) != 0);
    }
    r
}

/// `rows`（每条 `≤ 0`，变量都 ≥ 0）无解
fn infeasible(mut rows: Vec<Row>, rng: &IntRanges) -> bool {
    // 变量非负；整数范围分析给出的无符号上下界（上界太大的不用，免得消元时溢出）
    let vars: Vec<Var> = rows.iter().flat_map(|r| r.coef.keys().copied()).collect::<alloc::collections::BTreeSet<_>>().into_iter().collect();
    for &v in &vars {
        let (lo, hi) = rng.get(v).map_or((0, None), |r| (r.umin.unsigned(), Some(r.umax.unsigned()).filter(|&h| h < 1 << 40)));
        rows.push(Lin::konst(i128::try_from(lo.min(1 << 40)).unwrap_or(0)).add(&Lin::var(v), -1));
        if let Some(h) = hi {
            rows.push(Lin::var(v).add(&Lin::konst(i128::try_from(h).unwrap_or(0)), -1));
        }
    }
    rows = rows.into_iter().map(tighten).collect();
    let mut vars = vars;
    while !vars.is_empty() {
        let v = vars.remove(0);
        let (mut pos, mut neg, mut rest): (Vec<Row>, Vec<Row>, Vec<Row>) = (Vec::new(), Vec::new(), Vec::new());
        for r in rows {
            match r.coef.get(&v).copied().unwrap_or(0) {
                c if c > 0 => pos.push(r),
                c if c < 0 => neg.push(r),
                _ => rest.push(r),
            }
        }
        for p in &pos {
            for q in &neg {
                let (a, b) = (p.coef[&v], -q.coef[&v]);
                let r = tighten(p.scale(b).add(&q.scale(a), 1));
                if r.coef.is_empty() {
                    if r.k > 0 {
                        return true;
                    }
                    continue;
                }
                rest.push(r);
            }
        }
        if rest.len() > MAX_ROWS {
            return false;
        }
        rows = rest;
    }
    rows.iter().any(|r| r.coef.is_empty() && r.k > 0)
}

/// 已知事实下能证出 `lin ≤ 0`
fn proves(facts: &[Row], lin: &Lin, rng: &IntRanges) -> bool {
    let mut rows = facts.to_vec();
    // 取反：lin ≥ 1，即 -lin + 1 ≤ 0
    rows.push(lin.scale(-1).add(&Lin::konst(1), 1));
    infeasible(rows, rng)
}

/// 比较 `pred a b` 写成要同时成立的不等式（`≤ 0`）；只认无符号比较与 eq
fn as_rows(pred: ICmpPredicate, a: &Lin, b: &Lin) -> Option<Vec<Row>> {
    let lt = |x: &Lin, y: &Lin| x.add(y, -1).add(&Lin::konst(1), 1);
    let le = |x: &Lin, y: &Lin| x.add(y, -1);
    Some(match pred {
        ICmpPredicate::Ult => alloc::vec![lt(a, b)],
        ICmpPredicate::Ule => alloc::vec![le(a, b)],
        ICmpPredicate::Ugt => alloc::vec![lt(b, a)],
        ICmpPredicate::Uge => alloc::vec![le(b, a)],
        ICmpPredicate::Eq => alloc::vec![le(a, b), le(b, a)],
        _ => return None,
    })
}

/// 一个比较成立时得到的事实；分解要的前提另外交回。最后一项是前几行是比较本身（判定时要证的；其余是分解附带、
/// 无条件成立的事实）
fn fact_rows(ssa: &StaticSingleAssignment<'_>, cmp: &llvm::ICmpOp, holds: bool) -> Option<(Vec<Row>, Vec<Lin>, Vec<(Row, Lin)>, usize)> {
    let ctx = ssa.ctx();
    let pred = if holds { cmp.predicate } else { cmp.predicate.inverse() };
    // 区间判断 `(x - c) <u K`（c、K 是常量，c + K 不超过值域）：成立时 c ≤ x ≤ c + K - 1，不需要"不回绕"的前提——x < c 时
    // 减出来回绕成很大的数，比较不成立（deflate find_match 的 `match_len as usize - 1 >= 258` 合进分支条件之后）
    if matches!(pred, ICmpPredicate::Ult | ICmpPredicate::Ule)
        && let Some(add) = ssa.value(cmp.lhs).defining::<llvm::AddOp>()
        && let (Some(cm), Some(k)) = (ssa.const_u64(add.rhs), ssa.const_u64(cmp.rhs))
        && let Some(w) = ctx.scalar_int_width(ssa.value(cmp.lhs).ty()).filter(|&w| w <= 64)
    {
        let modulus: i128 = 1i128 << w;
        let c = modulus - i128::from(cm);
        let hi = if pred == ICmpPredicate::Ult { i128::from(k) - 1 } else { i128::from(k) };
        if c > 0 && c < modulus && hi >= 0 && c + hi < modulus {
            let d = decompose(ssa, add.lhs, DEPTH);
            let (x, facts) = if d.needs.is_empty() && d.cond.is_empty() { (d.lin, d.facts) } else { (Lin::var(add.lhs), Vec::new()) };
            let mut rows = alloc::vec![x.add(&Lin::konst(c + hi), -1), Lin::konst(c).add(&x, -1)];
            rows.extend(facts);
            // 两行都是比较本身（c ≤ x 不是附带事实：当成已知会先假设了要证的，`checked_add(u32::MAX, i)` 的溢出判断
            // `(i + MAX) <u MAX` 被判成恒真，i = 0 时错，probe intops O0）
            return Some((rows, Vec::new(), Vec::new(), 2));
        }
    }
    let (a, b) = (decompose(ssa, cmp.lhs, DEPTH), decompose(ssa, cmp.rhs, DEPTH));
    let mut rows = as_rows(pred, &a.lin, &b.lin)?;
    rows.extend(a.facts);
    rows.extend(b.facts);
    let mut needs = a.needs;
    needs.extend(b.needs);
    let mut cond = a.cond;
    cond.extend(b.cond);
    let main = if pred == ICmpPredicate::Eq { 2 } else { 1 };
    Some((rows, needs, cond, main))
}

/// 带前提的事实：前提从 `facts` 证得出的加进去（加了一条可能让别的前提证得出，至多两轮）
fn add_cond(facts: &mut Vec<Row>, cond: &[(Row, Lin)], rng: &IntRanges) {
    let mut left: Vec<&(Row, Lin)> = cond.iter().collect();
    for _ in 0..2 {
        let before = left.len();
        let mut rest = Vec::new();
        for c in left {
            if proves(facts, &c.1.scale(-1), rng) {
                facts.push(c.0.clone());
            } else {
                rest.push(c);
            }
        }
        left = rest;
        if left.is_empty() || left.len() == before {
            break;
        }
    }
}

/// 从块 `from` 跳到 `to` 时传的块参数（`llvm.br` / `llvm.cond_br`，只有一条边到 `to`）
fn edge_args(ssa: &StaticSingleAssignment<'_>, from: BlockId, to: BlockId) -> Option<Vec<ValueId>> {
    let t = ssa.block(from).last_op()?;
    if let Some(br) = ssa.op(t).get::<llvm::BrOp>() {
        return (br.dest == to).then_some(br.dest_operands);
    }
    let br = ssa.op(t).get::<llvm::CondBrOp>()?;
    match (br.true_dest == to, br.false_dest == to) {
        (true, false) => Some(br.true_dest_operands),
        (false, true) => Some(br.false_dest_operands),
        _ => None,
    }
}

/// `v` 是 `add x, c`（c 为常量）时的（x, c）
fn add_const(ssa: &StaticSingleAssignment<'_>, v: ValueId) -> Option<(ValueId, i128)> {
    let ctx = ssa.ctx();
    let a = ssa.value(v).defining::<llvm::AddOp>()?;
    let c = |w: ValueId| -> Option<i128> { ApInt::of_attr(ctx, ssa.value(w).defining::<llvm::ConstantOp>()?.value, ctx.int(128)).map(mlirformat::ApInt::signed) };
    c(a.rhs).map(|k| (a.lhs, k)).or_else(|| c(a.lhs).map(|k| (a.rhs, k)))
}

/// 块 `b` 的前驱，按块在 region 里的次序，不重复
fn preds(ssa: &StaticSingleAssignment<'_>, b: BlockId) -> Vec<BlockId> {
    let mut v: Vec<BlockId> = ssa.block(b).preds().iter().filter_map(|u| ssa.op(u.op).parent_block()).collect();
    v.sort_unstable_by_key(|&p| ssa.block(p).index());
    v.dedup();
    v
}

/// 循环头 `h`（只有一条从循环外进来的边）处的归纳事实：
/// - 进来那条边若是 `cond_br` 的一边，它的条件成立；
/// - 计数器 k（进来时常量 k0，每条回边传 k + 1）与另一个块参数 a（进来时 a0，每条回边传 a + d，d 为常量）：
///   a = a0 + d·(k − k0)。d < 0 时要每条回边上的 `add a, d` 不回绕（a ≥ −d 由那个 add 所在块的事实证出，不用归纳事实，
///   免得循环论证）；d > 0 不做（可能回绕）。crc32fast 的 `for _ in 0..4 { …; buf = &buf[16..] }`：len = len0 − 16·k，
///   加上 len0 ≥ 64、k < 4 推出 len ≥ 16，每字节的越界检查都折掉
fn induction_facts(dt: &Dom<'_, '_>, h: BlockId, rng: &IntRanges) -> Vec<Row> {
    let ssa = dt.ir();
    let ctx = ssa.ctx();
    let mut out = Vec::new();
    let (outside, latches): (Vec<BlockId>, Vec<BlockId>) = preds(ssa, h).into_iter().partition(|&p| !dt.dominates(h, p));
    let [p] = outside[..] else { return out };
    if latches.is_empty() {
        return out;
    }
    let Some(entry) = edge_args(ssa, p, h) else { return out };
    // 进来那条边的条件
    if let Some(t) = ssa.block(p).last_op() {
        if let Some(br) = ssa.op(t).get::<llvm::CondBrOp>() {
            if br.true_dest != br.false_dest {
                if let Some(cmp) = ssa.value(br.condition).defining::<llvm::ICmpOp>() {
                    if let Some((rows, needs, _, _)) = fact_rows(ssa, &cmp, br.true_dest == h) {
                        if needs.is_empty() {
                            out.extend(rows);
                        }
                    }
                }
            }
        }
    }
    let args = ssa.block(h).args().to_vec();
    let backs: Option<Vec<Vec<ValueId>>> = latches.iter().map(|&l| edge_args(ssa, l, h)).collect();
    let Some(backs) = backs else { return out };
    if entry.len() != args.len() || backs.iter().any(|b| b.len() != args.len()) {
        return out;
    }
    // 每条回边上第 i 个参数都是 add(a_i, d) 时的 d
    let step = |i: usize| -> Option<i128> {
        let mut d = None;
        for b in &backs {
            let (x, c) = add_const(ssa, b[i])?;
            if x != args[i] || d.is_some_and(|e| e != c) {
                return None;
            }
            d = Some(c);
        }
        d
    };
    // 计数器的 k + 1 也不能回绕：i64 的要 2^64 圈，不管；更窄的要在那个 add 所在块证出 k ≤ 2^w − 2
    let no_wrap_inc = |i: usize| -> bool {
        let w = match ctx.ty_data(ssa.value(args[i]).ty()) {
            TypeData::Integer { width, .. } => width,
            &TypeData::Index => &64,
            _ => return false,
        };
        w >= &64
            || backs.iter().all(|b| {
                let Some(blk) = ssa.value(b[i]).defining_op().and_then(|d| ssa.op(d).parent_block()) else { return false };
                let facts = facts_at_plain(dt, blk, rng);
                proves(&facts, &Lin::var(args[i]).add(&Lin::konst((1i128 << w) - 2), -1), rng)
            })
    };
    let counters: Vec<(usize, i128)> = (0..args.len()).filter(|&i| step(i) == Some(1) && no_wrap_inc(i)).filter_map(|i| ssa.const_u64(entry[i]).map(|c| (i, i128::from(c)))).collect();
    for &(k, k0) in &counters {
        for j in 0..args.len() {
            if j == k {
                continue;
            }
            let Some(d) = step(j).filter(|&d| d < 0) else { continue };
            // 每条回边的 add a, d 不回绕：a + d ≥ 0
            let safe = backs.iter().all(|b| {
                let Some(def) = ssa.value(b[j]).defining_op() else { return false };
                let Some(blk) = ssa.op(def).parent_block() else { return false };
                let facts = facts_at_plain(dt, blk, rng);
                proves(&facts, &Lin::var(args[j]).add(&Lin::konst(d), 1).scale(-1), rng)
            });
            if !safe {
                continue;
            }
            // a − a0 − d·k + d·k0 = 0
            let e = Lin::var(args[j]).add(&Lin::var(entry[j]), -1).add(&Lin::var(args[k]).scale(d), -1).add(&Lin::konst(d * k0), 1);
            out.push(e.clone());
            out.push(e.scale(-1));
        }
    }
    out
}

/// 块 `b` 处成立的事实（含循环头的归纳事实，见 [`induction_facts`]）
fn facts_at(dt: &Dom<'_, '_>, b: BlockId, rng: &IntRanges) -> Vec<Row> {
    facts_from(dt, b, rng, Ind::Old, None, &[])
}

/// 同 [`facts_at`]，不含归纳事实（证归纳事实的前提时用）
fn facts_at_plain(dt: &Dom<'_, '_>, b: BlockId, rng: &IntRanges) -> Vec<Row> {
    facts_from(dt, b, rng, Ind::Off, None, &[])
}

/// 支配者里的循环头加什么归纳事实
#[derive(Clone, Copy)]
enum Ind {
    /// 不加
    Off,
    /// [`induction_facts`]
    Old,
}

/// 块 `b` 处成立的事实：它和它的支配者里，只有一个前驱、由 `cond_br` 的一边进来的那些块带来的条件；
/// `induction` 时支配者里的循环头另加 [`induction_facts`]
/// 拆条件的层数上限
const CONJ_DEPTH: u32 = 4;

/// 条件 `v` 取值 `holds` 时一定成立的比较：比较本身；`and` 为真时两边都为真、`or` 为假时两边都为假（simplify-cfg 把几个
/// 判断合成一条分支后照样用得上：deflate find_match 的 `next == 0 || dist > max || len - 1 >= 258`）；`xor c, true` 取反
fn conjuncts(ssa: &StaticSingleAssignment<'_>, v: ValueId, holds: bool, out: &mut Vec<(llvm::ICmpOp, bool)>, depth: u32) {
    let ctx = ssa.ctx();
    let Some(d) = ssa.value(v).defining_op() else { return };
    let op = ssa.op(d);
    if let Some(c) = op.get::<llvm::ICmpOp>() {
        out.push((c, holds));
        return;
    }
    if depth == 0 {
        return;
    }
    if let Some(a) = op.get::<llvm::AndOp>() {
        if holds {
            conjuncts(ssa, a.lhs, true, out, depth - 1);
            conjuncts(ssa, a.rhs, true, out, depth - 1);
        }
    } else if let Some(o) = op.get::<llvm::OrOp>() {
        if !holds {
            conjuncts(ssa, o.lhs, false, out, depth - 1);
            conjuncts(ssa, o.rhs, false, out, depth - 1);
        }
    } else if let Some(x) = op.get::<llvm::XOrOp>()
        && ssa.const_u64(x.rhs) == Some(1)
        && ctx.scalar_int_width(ssa.value(v).ty()) == Some(1)
    {
        conjuncts(ssa, x.lhs, !holds, out, depth - 1);
    }
}

fn facts_from(dt: &Dom<'_, '_>, b: BlockId, rng: &IntRanges, ind: Ind, skip: Option<BlockId>, extra: &[Row]) -> Vec<Row> {
    let ssa = dt.ir();
    let mut base: Vec<Row> = extra.to_vec();
    let mut guarded: Vec<(Vec<Row>, Vec<Lin>)> = Vec::new();
    let mut conds: Vec<(Row, Lin)> = Vec::new();
    let mut cur = Some(b);
    while let Some(x) = cur {
        let preds = preds(ssa, x);
        if preds.len() > 1 && skip != Some(x) {
            match ind {
                Ind::Off => {}
                Ind::Old => base.extend(induction_facts(dt, x, rng)),
            }
        }
        if let [p] = preds[..] {
            if let Some(t) = ssa.block(p).last_op() {
                if let Some(br) = ssa.op(t).get::<llvm::CondBrOp>() {
                    if br.true_dest != br.false_dest {
                        let holds = br.true_dest == x;
                        let mut cmps = Vec::new();
                        conjuncts(ssa, br.condition, holds, &mut cmps, CONJ_DEPTH);
                        for (cmp, holds) in cmps {
                            if let Some((rows, needs, cond, _)) = fact_rows(ssa, &cmp, holds) {
                                conds.extend(cond);
                                if needs.is_empty() {
                                    base.extend(rows);
                                } else {
                                    guarded.push((rows, needs));
                                }
                            }
                        }
                    }
                }
            }
        }
        cur = dt.idom(x);
    }
    // 带前提的事实：前提能从无前提的事实证出才用
    add_cond(&mut base, &conds, rng);
    let mut facts = base.clone();
    for (rows, needs) in guarded {
        if needs.iter().all(|n| proves(&base, &n.scale(-1), rng)) {
            facts.extend(rows);
        }
    }
    add_cond(&mut facts, &conds, rng);
    facts
}

/// 能证出结果的比较
pub(crate) fn decide_by_constraints(dt: &Dom<'_, '_>, rng: &IntRanges) -> Vec<(OpId, bool)> {
    let ssa = dt.ir();
    let mut out = Vec::new();
    for &b in ssa.region(dt.region()).blocks() {
        if !dt.reachable(b) {
            continue;
        }
        let cmps: Vec<(OpId, llvm::ICmpOp)> = ssa.block(b).ops().filter_map(|o| ssa.op(o).get::<llvm::ICmpOp>().map(|c| (o, c))).collect();
        if cmps.is_empty() {
            continue;
        }
        let facts = facts_at(dt, b, rng);
        for (o, cmp) in cmps {
            for holds in [true, false] {
                let Some((rows, needs, cond, n_main)) = fact_rows(ssa, &cmp, holds) else { break };
                // 分解的前提与附带事实
                let side: Vec<Row> = rows.iter().skip(n_main).cloned().collect();
                let mut known = facts.clone();
                known.extend(side);
                add_cond(&mut known, &cond, rng);
                if !needs.iter().all(|n| proves(&known, &n.scale(-1), rng)) {
                    continue;
                }
                let main: Vec<Row> = rows.iter().take(n_main).cloned().collect();
                if !main.is_empty() && main.iter().all(|g| proves(&known, g, rng)) {
                    out.push((o, holds));
                    break;
                }
            }
        }
    }
    out
}
