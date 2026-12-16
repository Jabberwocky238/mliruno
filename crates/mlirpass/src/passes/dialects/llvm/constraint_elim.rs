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

use alloc::collections::{BTreeMap, BTreeSet};
use core::cell::RefCell;
use alloc::vec::Vec;

use mlircontext::{Attribute, OpId, Traits, ValueId};
use mlirformat::ConstQuery;
use mlirformat::dialects::llvm::{self, ICmpPredicate};
use mlirformat::{At, Exec, SsaCfg};

use super::super::super::conversions::Build;

use super::loops::Cfg;
use crate::behaviors::IntRanges;
use crate::passes::manager::{isolated_children, run_each};
use crate::{Pass, PassCx, PassError};

/// 值分解的深度上限
const DEPTH: usize = 4;
/// 消元时不等式条数上限（超过就放弃这次证明）
const MAX_ROWS: usize = 400;

/// 用支配条件折无符号比较
pub struct ConstraintElimination {
    flags: Flags,
}

impl Default for ConstraintElimination {
    fn default() -> Self {
        Self { flags: Flags::from_env() }
    }
}

impl ConstraintElimination {
    pub fn new() -> Self {
        Self::default()
    }
}

impl Pass for ConstraintElimination {
    fn name(&self) -> &str {
        "llvm-constraint-elim"
    }

    fn per_function(&self) -> bool {
        true
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'a>, op: OpId, exec: &dyn Exec) -> Result<(), PassError> {
        let fl = self.flags;
        let ctx = cx.ctx();
        if !ctx.has_trait(ssa.op(op).data(), Traits::IS_ISOLATED_FROM_ABOVE) || ssa.op(op).is::<mlirformat::dialects::builtin::ModuleOp>() {
            let children = isolated_children(ctx, ssa, op);
            return run_each(self, cx, ssa, children, exec);
        }
        let rng = IntRanges::analyze(ssa, op);
        for r in ssa.op(op).regions().to_vec() {
            let Some(cfg) = Cfg::new(ssa, r) else { continue };
            let decided = decide(fl, ssa, &cfg, &rng);
            for (o, k) in decided {
                let res = ssa.op(o).results()[0];
                let c = Build::new(ssa, cx.dialects()).value(&llvm::ConstantOp { value: Attribute::Bool(k), res: mlircontext::Type::I1, ..Default::default() }, At::Before(o));
                ssa.value_mut(res).replace_all_uses(c);
                ssa.op_mut(o).erase();
            }
        }
        Ok(())
    }
}

/// 变量：SSA 值
type Var = ValueId;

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

/// 试验开关（建 pass 时读一次，按值传进用到的函数）：
/// `loopinv`：MLIRUNO_EXP_LOOPINV，循环不变式归纳（[`loop_invariants`]）及它用到的几处分解（有符号比较、trunc、cttz、
/// 带一个前提的不回绕事实）；`rangedec`：MLIRUNO_EXP_RANGEDEC，区间判断里 x 的分解带前提时也用；
/// `tripbound`：MLIRUNO_EXP_TRIPBOUND，计数器与指针同步走到 end 时给出循环次数上界
#[derive(Clone, Copy)]
struct Flags {
    loopinv: bool,
    rangedec: bool,
    tripbound: bool,
}

impl Flags {
    fn from_env() -> Self {
        let on = |n: &str| std::env::var_os(n).is_some();
        Flags { loopinv: on("MLIRUNO_EXP_LOOPINV"), rangedec: on("MLIRUNO_EXP_RANGEDEC"), tripbound: on("MLIRUNO_EXP_TRIPBOUND") }
    }
}

/// select 是无符号 min（`Some(true)`）/ max（`Some(false)`）的形状（cmp::min / max）
fn umin_umax(ssa: &SsaCfg<'_>, sel: &llvm::SelectOp) -> Option<bool> {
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

fn decompose(fl: Flags, ssa: &SsaCfg<'_>, v: ValueId, depth: usize) -> Decomp {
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
                let d = decompose(fl, ssa, x, depth - 1);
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
        return decompose(fl, ssa, z.arg, depth - 1);
    }
    if fl.loopinv {
        // cttz ≤ 位宽
        if op.is::<llvm::CountTrailingZerosOp>()
            && let Some(w) = ssa.value(v).ty().scalar_int_width()
        {
            return Decomp { lin: Lin::var(v), facts: alloc::vec![Lin::var(v).add(&Lin::konst(i128::from(w)), -1)], ..Default::default() };
        }
        // trunc：源值放得下（≤ 2^w − 1）时与源值相等——带前提的事实，证不出时 v 仍只是变量
        if let Some(t) = op.get::<llvm::TruncOp>()
            && let Some(w) = ssa.value(v).ty().scalar_int_width().filter(|&w| w < 64)
        {
            let d = decompose(fl, ssa, t.arg, depth - 1);
            if !d.needs.is_empty() {
                return plain();
            }
            let me = Lin::var(v);
            let need = Lin::konst((1i128 << w) - 1).add(&d.lin, -1);
            let mut cond = d.cond;
            cond.push((me.add(&d.lin, -1), need.clone()));
            cond.push((d.lin.add(&me, -1), need));
            return Decomp { lin: me, needs: Vec::new(), facts: d.facts, cond };
        }
    }
    if let Some(s) = op.get::<llvm::LShrOp>() {
        if let Some(k) = ssa.const_u64(s.rhs).filter(|&k| k < 62) {
            let x = decompose(fl, ssa, s.lhs, depth - 1);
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
            let n = c.value.int_at(&mlircontext::Type::int(128)).map(mlircontext::ApInt::signed)?;
            (n < 0).then_some(n)
        };
        for (x, c) in [(a.lhs, a.rhs), (a.rhs, a.lhs)] {
            if let Some(n) = neg(c) {
                let dx = decompose(fl, ssa, x, depth - 1);
                let lin = dx.lin.add(&Lin::konst(n), 1);
                let mut needs = dx.needs;
                needs.push(lin.clone());
                return Decomp { lin, needs, facts: dx.facts, cond: dx.cond };
            }
        }
        // add x, y（含正常数）：v ≤ x + y；不回绕（x + y ≤ 2^w - 1 证得出）时还有 v ≥ x + y
        let (dx, dy) = (decompose(fl, ssa, a.lhs, depth - 1), decompose(fl, ssa, a.rhs, depth - 1));
        let sum = dx.lin.add(&dy.lin, 1);
        let mut d = no_wrap(fl, ssa, v, sum.clone(), [dx, dy]);
        if let Some(w) = ssa.value(v).ty().scalar_int_width().filter(|&w| w <= 64)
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
            let dx = decompose(fl, ssa, s.lhs, depth - 1);
            let lin = dx.lin.scale(1i128 << k);
            return no_wrap(fl, ssa, v, lin, [dx, Decomp { lin: Lin::konst(0), ..Default::default() }]);
        }
        return plain();
    }
    if let Some(m) = op.get::<llvm::MulOp>() {
        for (x, c) in [(m.lhs, m.rhs), (m.rhs, m.lhs)] {
            if let Some(k) = ssa.const_u64(c).filter(|&k| k < 1 << 40) {
                let dx = decompose(fl, ssa, x, depth - 1);
                let lin = dx.lin.scale(i128::from(k));
                return no_wrap(fl, ssa, v, lin, [dx, Decomp { lin: Lin::konst(0), ..Default::default() }]);
            }
        }
        return plain();
    }
    if let Some(s) = op.get::<llvm::SubOp>() {
        let (dx, dy) = (decompose(fl, ssa, s.lhs, depth - 1), decompose(fl, ssa, s.rhs, depth - 1));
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
        && let Some(w) = ssa.value(v).ty().scalar_int_width().filter(|&w| w <= 64)
    {
        let da = decompose(fl, ssa, u.a, depth - 1);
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
fn no_wrap(fl: Flags, _: &SsaCfg<'_>, v: ValueId, lin: Lin, parts: [Decomp; 2]) -> Decomp {
    let [a, b] = parts;
    let me = Lin::var(v);
    // 子式自己带前提（如 add x, -c 要 x ≥ c）时这条事实不一定成立：不加（与原来一样只当变量，不引入新前提）
    if !a.needs.is_empty() || !b.needs.is_empty() {
        // 只有一个前提时记成带前提的事实（前提成立时子式就是它的线性式）：find_match 的 probe_len = (p − pos) + tz / 8
        if fl.loopinv && a.needs.len() + b.needs.len() == 1 {
            let need = a.needs.iter().chain(&b.needs).next().cloned().unwrap_or_default();
            let mut facts = a.facts;
            facts.extend(b.facts);
            let mut cond = a.cond;
            cond.extend(b.cond);
            cond.push((me.add(&lin, -1), need));
            return Decomp { lin: me, needs: Vec::new(), facts, cond };
        }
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
fn infeasible(fl: Flags, mut rows: Vec<Row>, rng: &IntRanges) -> bool {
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
    // 验证中（MLIRUNO_EXP_LOOPINV）：每步先消正负两边条数乘积最小的变量（固定按编号消时 compress_inner 的回边证明
    // 动辄上千条、超上限放弃）
    let greedy = fl.loopinv;
    let mut vars = vars;
    while !vars.is_empty() {
        let v = if greedy {
            let cost = |v: &Var| {
                let (p, n) = rows.iter().fold((0usize, 0usize), |(p, n), r| match r.coef.get(v).copied().unwrap_or(0) {
                    c if c > 0 => (p + 1, n),
                    c if c < 0 => (p, n + 1),
                    _ => (p, n),
                });
                p * n
            };
            let at = (0..vars.len()).min_by_key(|&i| cost(&vars[i])).unwrap_or(0);
            vars.remove(at)
        } else {
            vars.remove(0)
        };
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
        // 重复的行去掉
        if greedy {
            rest.sort_by(|a, b| (&a.coef, a.k).cmp(&(&b.coef, b.k)));
            rest.dedup();
        }
        rows = rest;
    }
    rows.iter().any(|r| r.coef.is_empty() && r.k > 0)
}

/// 与 `lin` 相关的事实：从 `lin` 的变量出发、经共有变量连到的（至多三层）；其余的事实对证 `lin` 没用（去掉事实只会证得少，不会错）
fn relevant(facts: &[Row], lin: &Lin) -> Vec<Row> {
    let mut seen: BTreeSet<Var> = lin.coef.keys().copied().collect();
    let mut keep = alloc::vec![false; facts.len()];
    for _ in 0..3 {
        let mut grew = false;
        for (i, r) in facts.iter().enumerate() {
            if !keep[i] && (r.coef.is_empty() || r.coef.keys().any(|v| seen.contains(v))) {
                keep[i] = true;
                seen.extend(r.coef.keys().copied());
                grew = true;
            }
        }
        if !grew {
            break;
        }
    }
    facts.iter().zip(keep).filter(|(_, k)| *k).map(|(r, _)| r.clone()).collect()
}

/// 已知事实下能证出 `lin ≤ 0`
fn proves(fl: Flags, facts: &[Row], lin: &Lin, rng: &IntRanges) -> bool {
    let mut rows = if fl.loopinv { relevant(facts, lin) } else { facts.to_vec() };
    // 取反：lin ≥ 1，即 -lin + 1 ≤ 0
    rows.push(lin.scale(-1).add(&Lin::konst(1), 1));
    infeasible(fl, rows, rng)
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

fn inverse(p: ICmpPredicate) -> Option<ICmpPredicate> {
    Some(match p {
        ICmpPredicate::Ult => ICmpPredicate::Uge,
        ICmpPredicate::Ule => ICmpPredicate::Ugt,
        ICmpPredicate::Ugt => ICmpPredicate::Ule,
        ICmpPredicate::Uge => ICmpPredicate::Ult,
        ICmpPredicate::Eq => ICmpPredicate::Ne,
        ICmpPredicate::Ne => ICmpPredicate::Eq,
        ICmpPredicate::Slt => ICmpPredicate::Sge,
        ICmpPredicate::Sle => ICmpPredicate::Sgt,
        ICmpPredicate::Sgt => ICmpPredicate::Sle,
        ICmpPredicate::Sge => ICmpPredicate::Slt,
    })
}

/// 一个比较成立时得到的事实；分解要的前提另外交回。最后一项是前几行是比较本身（判定时要证的；其余是分解附带、
/// 无条件成立的事实）
fn fact_rows(fl: Flags, ssa: &SsaCfg<'_>, cmp: &llvm::ICmpOp, holds: bool) -> Option<(Vec<Row>, Vec<Lin>, Vec<(Row, Lin)>, usize)> {
    let pred = if holds { cmp.predicate } else { inverse(cmp.predicate)? };
    // 区间判断 `(x - c) <u K`（c、K 是常量，c + K 不超过值域）：成立时 c ≤ x ≤ c + K - 1，不需要"不回绕"的前提——x < c 时
    // 减出来回绕成很大的数，比较不成立（deflate find_match 的 `match_len as usize - 1 >= 258` 合进分支条件之后）
    if matches!(pred, ICmpPredicate::Ult | ICmpPredicate::Ule)
        && let Some(add) = ssa.value(cmp.lhs).defining::<llvm::AddOp>()
        && let (Some(cm), Some(k)) = (ssa.const_u64(add.rhs), ssa.const_u64(cmp.rhs))
        && let Some(w) = ssa.value(cmp.lhs).ty().scalar_int_width().filter(|&w| w <= 64)
    {
        let modulus: i128 = 1i128 << w;
        let c = modulus - i128::from(cm);
        let hi = if pred == ICmpPredicate::Ult { i128::from(k) - 1 } else { i128::from(k) };
        if c > 0 && c < modulus && hi >= 0 && c + hi < modulus {
            let d = decompose(fl, ssa, add.lhs, DEPTH);
            // 试验中（开关 MLIRUNO_EXP_RANGEDEC）：分解带前提（不回绕等）时也用分解出的线性式，前提交回给判定去证
            // （同其余比较）。原来一律退回变量本身，`(and(p, 0x7fff) + zext(umax(n, 1))) − 1 <u 33026` 里 and / umax 的界
            // 全用不上——deflate find_match 每圈两次字典下标检查（下标 ≤ 32767 + 257 − 1）
            if fl.rangedec && !(d.needs.is_empty() && d.cond.is_empty()) {
                let x = d.lin;
                let mut rows = alloc::vec![x.add(&Lin::konst(c + hi), -1), Lin::konst(c).add(&x, -1)];
                rows.extend(d.facts);
                return Some((rows, d.needs, d.cond, 2));
            }
            let (x, facts) = if d.needs.is_empty() && d.cond.is_empty() { (d.lin, d.facts) } else { (Lin::var(add.lhs), Vec::new()) };
            let mut rows = alloc::vec![x.add(&Lin::konst(c + hi), -1), Lin::konst(c).add(&x, -1)];
            rows.extend(facts);
            // 两行都是比较本身（c ≤ x 不是附带事实：当成已知会先假设了要证的，`checked_add(u32::MAX, i)` 的溢出判断
            // `(i + MAX) <u MAX` 被判成恒真，i = 0 时错，probe intops O0）
            return Some((rows, Vec::new(), Vec::new(), 2));
        }
    }
    // 有符号比较：两边都 ≤ 2^(w−1) − 1（非负）时同无符号比较——两条前提（验证中：MLIRUNO_EXP_LOOPINV）
    let unsigned = |p: ICmpPredicate| match p {
        ICmpPredicate::Slt => Some(ICmpPredicate::Ult),
        ICmpPredicate::Sle => Some(ICmpPredicate::Ule),
        ICmpPredicate::Sgt => Some(ICmpPredicate::Ugt),
        ICmpPredicate::Sge => Some(ICmpPredicate::Uge),
        _ => None,
    };
    let signed = if fl.loopinv { unsigned(pred).zip(ssa.value(cmp.lhs).ty().scalar_int_width().filter(|&w| w <= 64)) } else { None };
    let pred = signed.map_or(pred, |(u, _)| u);
    let (a, b) = (decompose(fl, ssa, cmp.lhs, DEPTH), decompose(fl, ssa, cmp.rhs, DEPTH));
    let mut rows = as_rows(pred, &a.lin, &b.lin)?;
    rows.extend(a.facts);
    rows.extend(b.facts);
    let mut needs = a.needs;
    needs.extend(b.needs);
    if let Some((_, w)) = signed {
        let smax = Lin::konst((1i128 << (w - 1)) - 1);
        needs.push(smax.add(&a.lin, -1));
        needs.push(smax.add(&b.lin, -1));
    }
    let mut cond = a.cond;
    cond.extend(b.cond);
    let main = if pred == ICmpPredicate::Eq { 2 } else { 1 };
    Some((rows, needs, cond, main))
}

/// 带前提的事实：前提从 `facts` 证得出的加进去（加了一条可能让别的前提证得出，至多两轮）
fn add_cond(fl: Flags, facts: &mut Vec<Row>, cond: &[(Row, Lin)], rng: &IntRanges) {
    let mut left: Vec<&(Row, Lin)> = cond.iter().collect();
    for _ in 0..2 {
        let before = left.len();
        let mut rest = Vec::new();
        for c in left {
            if proves(fl, facts, &c.1.scale(-1), rng) {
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
fn edge_args(fl: Flags, ssa: &SsaCfg<'_>, from: mlircontext::BlockId, to: mlircontext::BlockId) -> Option<Vec<ValueId>> {
    let t = ssa.block(from).last_op()?;
    if let Some(br) = ssa.op(t).get::<llvm::BrOp>() {
        return (br.dest == to).then_some(br.dest_operands);
    }
    // switch 只认缺省边是唯一一条进 `to` 的边（验证中：MLIRUNO_EXP_TRIPBOUND；BTreeMap search_node 的回边是三路比较的 switch 缺省边）
    if let Some(sw) = ssa.op(t).get::<llvm::SwitchOp>() {
        if !fl.tripbound {
            return None;
        }
        return (sw.default_destination == to && !sw.case_destinations.contains(&to)).then_some(sw.default_operands);
    }
    let br = ssa.op(t).get::<llvm::CondBrOp>()?;
    match (br.true_dest == to, br.false_dest == to) {
        (true, false) => Some(br.true_dest_operands),
        (false, true) => Some(br.false_dest_operands),
        _ => None,
    }
}

/// `v` 是 `add x, c`（c 为常量）时的（x, c）
fn add_const(ssa: &SsaCfg<'_>, v: ValueId) -> Option<(ValueId, i128)> {
    let a = ssa.value(v).defining::<llvm::AddOp>()?;
    let c = |w: ValueId| -> Option<i128> { ssa.value(w).defining::<llvm::ConstantOp>()?.value.int_at(&mlircontext::Type::int(128)).map(mlircontext::ApInt::signed) };
    c(a.rhs).map(|k| (a.lhs, k)).or_else(|| c(a.lhs).map(|k| (a.rhs, k)))
}

/// 循环头 `h`（只有一条从循环外进来的边）处的归纳事实：
/// - 进来那条边若是 `cond_br` 的一边，它的条件成立；
/// - 计数器 k（进来时常量 k0，每条回边传 k + 1）与另一个块参数 a（进来时 a0，每条回边传 a + d，d 为常量）：
///   a = a0 + d·(k − k0)。d < 0 时要每条回边上的 `add a, d` 不回绕（a ≥ −d 由那个 add 所在块的事实证出，不用归纳事实，
///   免得循环论证）；d > 0 不做（可能回绕）。crc32fast 的 `for _ in 0..4 { …; buf = &buf[16..] }`：len = len0 − 16·k，
///   加上 len0 ≥ 64、k < 4 推出 len ≥ 16，每字节的越界检查都折掉
fn induction_facts(fl: Flags, ssa: &SsaCfg<'_>, cfg: &Cfg, h: usize, rng: &IntRanges) -> Vec<Row> {
    let mut out = Vec::new();
    let hb = cfg.blocks[h];
    let (outside, latches): (Vec<usize>, Vec<usize>) = cfg.preds[h].iter().copied().partition(|&p| !cfg.dominates(h, p));
    let [p] = outside[..] else { return out };
    if latches.is_empty() {
        return out;
    }
    let Some(entry) = edge_args(fl, ssa, cfg.blocks[p], hb) else { return out };
    // 进来那条边的条件
    if let Some(t) = ssa.block(cfg.blocks[p]).last_op() {
        if let Some(br) = ssa.op(t).get::<llvm::CondBrOp>() {
            if br.true_dest != br.false_dest {
                if let Some(cmp) = ssa.value(br.condition).defining::<llvm::ICmpOp>() {
                    if let Some((rows, needs, _, _)) = fact_rows(fl, ssa, &cmp, br.true_dest == hb) {
                        if needs.is_empty() {
                            out.extend(rows);
                        }
                    }
                }
            }
        }
    }
    let args = ssa.block(hb).args().to_vec();
    let backs: Option<Vec<Vec<ValueId>>> = latches.iter().map(|&l| edge_args(fl, ssa, cfg.blocks[l], hb)).collect();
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
        let w = match ssa.value(args[i]).ty() {
            mlircontext::Type::Integer { width, .. } => *width,
            mlircontext::Type::Index => 64,
            _ => return false,
        };
        w >= 64
            || backs.iter().all(|b| {
                let Some(blk) = ssa.value(b[i]).defining_op().and_then(|d| ssa.op(d).parent_block()).and_then(|x| cfg.index(x)) else { return false };
                let facts = facts_at_plain(fl, ssa, cfg, blk, rng);
                proves(fl, &facts, &Lin::var(args[i]).add(&Lin::konst((1i128 << w) - 2), -1), rng)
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
                let Some(blk) = ssa.op(def).parent_block().and_then(|x| cfg.index(x)) else { return false };
                let facts = facts_at_plain(fl, ssa, cfg, blk, rng);
                proves(fl, &facts, &Lin::var(args[j]).add(&Lin::konst(d), 1).scale(-1), rng)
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
    // 验证中（MLIRUNO_EXP_TRIPBOUND）：计数器 k 与指针头参数 p 同步走（回边上 p' = gep p[1]），循环每圈都经过一个支配全部回边的
    // `cond_br (p == e)`、且继续的那一边支配全部回边，e = gep p₀[m]（同元素类型、m 在循环外）：p 从 p₀ 一格一格走、走到 e 就出去，
    // 所以 k − k₀ ≤ m（SCEV 的循环次数上界）。BTreeMap search_node 的 enumerate 计数器：m 是 zext(len: u16)，k + 1 的溢出检查折掉
    if fl.tripbound {
        let lay = crate::alias::LlvmLayout::<crate::alias::P64>::new();
        let elem_size = |g: &llvm::GEPOp| match &g.elem_type {
            mlircontext::Attribute::Type(t) => crate::alias::size_of(&lay, t),
            _ => None,
        };
        for &(k, k0) in &counters {
            for j in 0..args.len() {
                if j == k || !crate::alias::is_llvm_ptr(ssa.value(args[j]).ty()) {
                    continue;
                }
                // 回边上都是 p 加同一个常量字节步长
                let mut stride = None;
                let ok = backs.iter().all(|b| {
                    let Some(g) = ssa.value(b[j]).defining::<llvm::GEPOp>() else { return false };
                    if g.base != args[j] || !g.dynamic_indices.is_empty() {
                        return false;
                    }
                    let Some(off) = crate::alias::gep_offset(ssa, &g, &lay).filter(|&o| o > 0) else { return false };
                    if stride.is_some_and(|x| x != off) {
                        return false;
                    }
                    stride = Some(off);
                    true
                });
                let Some(st) = stride.filter(|_| ok) else { continue };
                // 支配全部回边的块里、以 p == e 判出去的 cond_br
                for (bi, &blk) in cfg.blocks.iter().enumerate() {
                    if !cfg.dominates(h, bi) || !latches.iter().all(|&l| cfg.dominates(bi, l)) {
                        continue;
                    }
                    let Some(t) = ssa.block(blk).last_op() else { continue };
                    let Some(br) = ssa.op(t).get::<llvm::CondBrOp>() else { continue };
                    let Some(ic) = ssa.value(br.condition).defining::<llvm::ICmpOp>() else { continue };
                    let cont = match ic.predicate {
                        ICmpPredicate::Eq => br.false_dest,
                        ICmpPredicate::Ne => br.true_dest,
                        _ => continue,
                    };
                    let Some(ci) = cfg.index(cont) else { continue };
                    if br.true_dest == br.false_dest || !latches.iter().all(|&l| cfg.dominates(ci, l)) {
                        continue;
                    }
                    let e = if ic.lhs == args[j] { ic.rhs } else if ic.rhs == args[j] { ic.lhs } else { continue };
                    let Some(eg) = ssa.value(e).defining::<llvm::GEPOp>() else { continue };
                    let dynamic = matches!(&eg.raw_constant_indices, mlircontext::Attribute::DenseArray { values, .. } if values.len() == 1);
                    if eg.base != entry[j] || eg.dynamic_indices.len() != 1 || !dynamic || elem_size(&eg).and_then(|n| i64::try_from(n).ok()) != Some(st) {
                        continue;
                    }
                    let m = eg.dynamic_indices[0];
                    // k − m − k₀ ≤ 0
                    out.push(Lin::var(args[k]).add(&Lin::var(m), -1).add(&Lin::konst(k0), -1));
                }
            }
        }
    }
    out
}

/// 块 `b` 处成立的事实（含循环头的归纳事实，见 [`induction_facts`]）
fn facts_at(fl: Flags, ssa: &SsaCfg<'_>, cfg: &Cfg, b: usize, rng: &IntRanges, memo: &InvMemo) -> Vec<Row> {
    facts_from(fl, ssa, cfg, b, rng, if fl.loopinv { Ind::Full(memo) } else { Ind::Old }, None, &[])
}

/// 同 [`facts_at`]，不含归纳事实（证归纳事实的前提时用）
fn facts_at_plain(fl: Flags, ssa: &SsaCfg<'_>, cfg: &Cfg, b: usize, rng: &IntRanges) -> Vec<Row> {
    facts_from(fl, ssa, cfg, b, rng, Ind::Off, None, &[])
}

/// 支配者里的循环头加什么归纳事实
#[derive(Clone, Copy)]
enum Ind<'m> {
    /// 不加
    Off,
    /// [`induction_facts`]（开关关着时）
    Old,
    /// [`InvMemo`] 里回边处不用别的循环事实证出的那份
    Shallow(&'m InvMemo),
    /// [`InvMemo`] 里回边处用了别的循环 `Shallow` 事实证出的那份
    Full(&'m InvMemo),
}

/// 每个循环头的归纳事实（[`induction_facts`] + [`loop_invariants`]），一个区域里只算一次
#[derive(Default)]
struct InvMemo {
    full: RefCell<BTreeMap<usize, Vec<Row>>>,
    shallow: RefCell<BTreeMap<usize, Vec<Row>>>,
}

impl InvMemo {
    fn get(&self, fl: Flags, ssa: &SsaCfg<'_>, cfg: &Cfg, h: usize, rng: &IntRanges, full: bool) -> Vec<Row> {
        let map = if full { &self.full } else { &self.shallow };
        if let Some(r) = map.borrow().get(&h) {
            return r.clone();
        }
        let mut r = induction_facts(fl, ssa, cfg, h, rng);
        r.extend(loop_invariants(fl, ssa, cfg, h, rng, if full { Ind::Shallow(self) } else { Ind::Off }));
        map.borrow_mut().insert(h, r.clone());
        r
    }
}

/// 候选不变式 `c`（`≤ 0`，含循环头参数）在头参数换成 `at` 后由 `known` 证得出：换进去的值先分解（附带事实、前提一并用）；
/// 只含一个头参数、换进去的是 min（证下界）/ max（证上界）时两边各证一次
fn holds_with(fl: Flags, ssa: &SsaCfg<'_>, rng: &IntRanges, known: &[Row], c: &Row, args: &[ValueId], at: &[ValueId], split: u32) -> bool {
    let present: Vec<usize> = (0..args.len()).filter(|&i| c.coef.contains_key(&args[i]) && at[i] != args[i]).collect();
    if let [i] = present[..]
        && split > 0
        && let Some(sel) = ssa.value(at[i]).defining::<llvm::SelectOp>()
        && let Some(min) = umin_umax(ssa, &sel)
        && (c.coef[&args[i]] < 0) == min
    {
        let (mut t, mut f) = (at.to_vec(), at.to_vec());
        t[i] = sel.true_value;
        f[i] = sel.false_value;
        return holds_with(fl, ssa, rng, known, c, args, &t, split - 1) && holds_with(fl, ssa, rng, known, c, args, &f, split - 1);
    }
    let mut known = known.to_vec();
    let (mut conds, mut needs) = (Vec::new(), Vec::new());
    // 同时代换：先取出各头参数的系数
    let mut r = c.clone();
    let coefs: Vec<(usize, i128)> = present.iter().map(|&i| (i, r.coef.remove(&args[i]).unwrap_or(0))).collect();
    for (i, s) in coefs {
        let d = decompose(fl, ssa, at[i], DEPTH);
        r = r.add(&d.lin.scale(s), 1);
        known.extend(d.facts);
        conds.extend(d.cond);
        needs.extend(d.needs);
    }
    add_cond(fl, &mut known, &conds, rng);
    needs.iter().all(|n| proves(fl, &known, &n.scale(-1), rng)) && proves(fl, &known, &r, rng)
}

/// 循环头 `h` 的不变式（验证中：MLIRUNO_EXP_LOOPINV）：候选取自 ① 进来时成立的、只含进来的值与循环外的值的事实（把进来的值换成
/// 头参数）② 每圈都经过的分支里头参数与循环外的值的比较（两个方向）③ 计数器 k（+1）与常量步长 d 的参数 a：a = a₀ + d·(k − k₀)
/// （d > 0 也做：不回绕由归纳假设证）。进来那条边证得出、且假设全部候选在头部成立时每条回边上都证得出的留下（Houdini：
/// 证不出的去掉再来，直到不变）。deflate find_match 的 match_len：进来 max(x, 1)、且 < max_match_len ≤ 258，回边上原样或
/// min(max_match_len, probe_len)（证得出 < max_match_len 才回来）——1 ≤ match_len < max_match_len；probe_len 的上界由内层
/// 循环的 p = p₀ + 8·k、k ≤ 窗口宽度给出
fn loop_invariants(fl: Flags, ssa: &SsaCfg<'_>, cfg: &Cfg, h: usize, rng: &IntRanges, ind: Ind<'_>) -> Vec<Row> {
    const MAX_CAND: usize = 32;
    let hb = cfg.blocks[h];
    let (outside, latches): (Vec<usize>, Vec<usize>) = cfg.preds[h].iter().copied().partition(|&p| !cfg.dominates(h, p));
    let [p] = outside[..] else { return Vec::new() };
    if latches.is_empty() {
        return Vec::new();
    }
    let Some(entry) = edge_args(fl, ssa, cfg.blocks[p], hb) else { return Vec::new() };
    let args = ssa.block(hb).args().to_vec();
    let backs: Option<Vec<Vec<ValueId>>> = latches.iter().map(|&l| edge_args(fl, ssa, cfg.blocks[l], hb)).collect();
    let Some(backs) = backs else { return Vec::new() };
    if entry.len() != args.len() || backs.iter().any(|b| b.len() != args.len()) {
        return Vec::new();
    }
    let int = |v: ValueId| ssa.value(v).ty().scalar_int_width().is_some_and(|w| w <= 64);
    let outside_val = |v: ValueId| ssa.value(v).block().and_then(|b| cfg.index(b)).is_none_or(|b| !cfg.dominates(h, b));
    let val = |v: ValueId| ssa.const_u64(v).map_or(Lin::var(v), |c| Lin::konst(i128::from(c)));
    // 进来时成立的事实
    let mut at_p = facts_from(fl, ssa, cfg, p, rng, Ind::Off, None, &[]);
    if let Some(t) = ssa.block(cfg.blocks[p]).last_op()
        && let Some(br) = ssa.op(t).get::<llvm::CondBrOp>()
        && br.true_dest != br.false_dest
    {
        let mut cmps = Vec::new();
        conjuncts(ssa, br.condition, br.true_dest == hb, &mut cmps, CONJ_DEPTH);
        for (cmp, holds) in cmps {
            if let Some((rows, needs, _, _)) = fact_rows(fl, ssa, &cmp, holds)
                && needs.is_empty()
            {
                at_p.extend(rows);
            }
        }
    }
    let mut cand: Vec<Row> = Vec::new();
    let mut push = |r: Row| {
        if r.coef.len() <= 3 && !r.coef.is_empty() && cand.len() < MAX_CAND && !cand.contains(&r) {
            cand.push(r);
        }
    };
    // ①
    for i in 0..args.len() {
        if !int(args[i]) {
            continue;
        }
        let e = entry[i];
        for r in &at_p {
            let Some(&c) = r.coef.get(&e) else { continue };
            if r.coef.keys().any(|&v| v != e && !outside_val(v)) {
                continue;
            }
            let mut s = r.clone();
            s.coef.remove(&e);
            push(s.add(&Lin::var(args[i]).scale(c), 1));
        }
    }
    // ②
    for (bi, &blk) in cfg.blocks.iter().enumerate() {
        if !cfg.dominates(h, bi) || !latches.iter().all(|&l| cfg.dominates(bi, l)) {
            continue;
        }
        let Some(t) = ssa.block(blk).last_op() else { continue };
        let Some(br) = ssa.op(t).get::<llvm::CondBrOp>() else { continue };
        let mut cmps = Vec::new();
        conjuncts(ssa, br.condition, true, &mut cmps, CONJ_DEPTH);
        for (c, _) in cmps {
            for (x, y) in [(c.lhs, c.rhs), (c.rhs, c.lhs)] {
                let x = ssa.value(x).defining::<llvm::ZExtOp>().map_or(x, |z| z.arg);
                let y = ssa.value(y).defining::<llvm::ZExtOp>().map_or(y, |z| z.arg);
                if args.contains(&x)
                    && int(x)
                    && outside_val(y)
                {
                    push(Lin::var(x).add(&val(y), -1));
                    push(val(y).add(&Lin::var(x), -1));
                }
            }
        }
    }
    // ③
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
    for k in 0..args.len() {
        let Some(k0) = ssa.const_u64(entry[k]).filter(|_| int(args[k]) && step(k) == Some(1)) else { continue };
        for j in 0..args.len() {
            let Some(d) = step(j).filter(|&d| j != k && d != 0 && int(args[j])) else { continue };
            let e = Lin::var(args[j]).add(&val(entry[j]), -1).add(&Lin::var(args[k]).scale(d), -1).add(&Lin::konst(d * i128::from(k0)), 1);
            push(e.scale(-1));
            push(e);
        }
    }
    // 进来那条边
    cand.retain(|c| holds_with(fl, ssa, rng, &at_p, c, &args, &entry, 2));
    // 回边（Houdini）
    let mut stable = false;
    for _ in 0..6 {
        let before = cand.len();
        for (li, &l) in latches.iter().enumerate() {
            let known = facts_from(fl, ssa, cfg, l, rng, ind, Some(h), &cand);
            let cur = cand.clone();
            cand.retain(|c| holds_with(fl, ssa, rng, &known, c, &args, &backs[li], 2));
            if cand.len() != cur.len() {
                break;
            }
        }
        if cand.len() == before {
            stable = true;
            break;
        }
    }
    if !stable || cand.is_empty() {
        return Vec::new();
    }
    // 候选里循环外的值的分解事实（进来时成立）
    let mut out = cand.clone();
    let vars: BTreeSet<ValueId> = cand.iter().flat_map(|r| r.coef.keys().copied()).filter(|v| !args.contains(v)).collect();
    for v in vars {
        let d = decompose(fl, ssa, v, DEPTH);
        if !d.needs.is_empty() {
            continue;
        }
        let mut k = at_p.clone();
        k.extend(d.facts.iter().cloned());
        for (row, need) in &d.cond {
            if proves(fl, &k, &need.scale(-1), rng) {
                out.push(row.clone());
            }
        }
        out.extend(d.facts);
    }
    out
}

/// 块 `b` 处成立的事实：它和它的支配者里，只有一个前驱、由 `cond_br` 的一边进来的那些块带来的条件；
/// `induction` 时支配者里的循环头另加 [`induction_facts`]
/// 拆条件的层数上限
const CONJ_DEPTH: u32 = 4;

/// 条件 `v` 取值 `holds` 时一定成立的比较：比较本身；`and` 为真时两边都为真、`or` 为假时两边都为假（simplify-cfg 把几个
/// 判断合成一条分支后照样用得上：deflate find_match 的 `next == 0 || dist > max || len - 1 >= 258`）；`xor c, true` 取反
fn conjuncts(ssa: &SsaCfg<'_>, v: ValueId, holds: bool, out: &mut Vec<(llvm::ICmpOp, bool)>, depth: u32) {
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
        && super::instcombine::width(ssa.value(v).ty()) == Some(1)
    {
        conjuncts(ssa, x.lhs, !holds, out, depth - 1);
    }
}

fn facts_from(fl: Flags, ssa: &SsaCfg<'_>, cfg: &Cfg, b: usize, rng: &IntRanges, ind: Ind<'_>, skip: Option<usize>, extra: &[Row]) -> Vec<Row> {
    let mut base: Vec<Row> = extra.to_vec();
    let mut guarded: Vec<(Vec<Row>, Vec<Lin>)> = Vec::new();
    let mut conds: Vec<(Row, Lin)> = Vec::new();
    let mut cur = Some(b);
    while let Some(x) = cur {
        if cfg.preds[x].len() > 1 && skip != Some(x) {
            match ind {
                Ind::Off => {}
                Ind::Old => base.extend(induction_facts(fl, ssa, cfg, x, rng)),
                Ind::Shallow(m) => base.extend(m.get(fl, ssa, cfg, x, rng, false)),
                Ind::Full(m) => base.extend(m.get(fl, ssa, cfg, x, rng, true)),
            }
        }
        if let [p] = cfg.preds[x][..] {
            if let Some(t) = ssa.block(cfg.blocks[p]).last_op() {
                if let Some(br) = ssa.op(t).get::<llvm::CondBrOp>() {
                    if br.true_dest != br.false_dest {
                        let holds = br.true_dest == cfg.blocks[x];
                        let mut cmps = Vec::new();
                        conjuncts(ssa, br.condition, holds, &mut cmps, CONJ_DEPTH);
                        for (cmp, holds) in cmps {
                            if let Some((rows, needs, cond, _)) = fact_rows(fl, ssa, &cmp, holds) {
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
        cur = cfg.idom(x);
    }
    // 带前提的事实：前提能从无前提的事实证出才用
    add_cond(fl, &mut base, &conds, rng);
    let mut facts = base.clone();
    for (rows, needs) in guarded {
        if needs.iter().all(|n| proves(fl, &base, &n.scale(-1), rng)) {
            facts.extend(rows);
        }
    }
    add_cond(fl, &mut facts, &conds, rng);
    facts
}

/// 能证出结果的比较
fn decide(fl: Flags, ssa: &SsaCfg<'_>, cfg: &Cfg, rng: &IntRanges) -> Vec<(OpId, bool)> {
    let mut out = Vec::new();
    let memo = InvMemo::default();
    for b in 0..cfg.blocks.len() {
        if !cfg.reachable(b) {
            continue;
        }
        let cmps: Vec<(OpId, llvm::ICmpOp)> = ssa.block(cfg.blocks[b]).ops().filter_map(|o| ssa.op(o).get::<llvm::ICmpOp>().map(|c| (o, c))).collect();
        if cmps.is_empty() {
            continue;
        }
        let facts = facts_at(fl, ssa, cfg, b, rng, &memo);
        for (o, cmp) in cmps {
            for holds in [true, false] {
                let Some((rows, needs, cond, n_main)) = fact_rows(fl, ssa, &cmp, holds) else { break };
                // 分解的前提与附带事实
                let side: Vec<Row> = rows.iter().skip(n_main).cloned().collect();
                let mut known = facts.clone();
                known.extend(side);
                add_cond(fl, &mut known, &cond, rng);
                if !needs.iter().all(|n| proves(fl, &known, &n.scale(-1), rng)) {
                    continue;
                }
                let main: Vec<Row> = rows.iter().take(n_main).cloned().collect();
                if !main.is_empty() && main.iter().all(|g| proves(fl, &known, g, rng)) {
                    out.push((o, holds));
                    break;
                }
            }
        }
    }
    out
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
    fn saturating_sub_bound(fl: Flags, ) {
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
        let mut ds = Dialects::new();
        ds.add(dialect!(Builtin));
        ds.add(dialect!(Llvm));
        let mut ctx = Context::new();
        ds.declare_traits(&mut ctx);
        let mut ssa = ds.parse(&ctx, src, &crate::test_exec()).unwrap();
        PassManager::new().add(ConstraintElimination::new()).run(PassCx::new(&ctx, &ds), &mut ssa, &crate::test_exec()).unwrap();
        ds.print(&ctx, &ssa, false, &crate::test_exec())
    }

    /// `for i in 0..n/2 { xs.swap(i, n-1-i) }`：从 `i < n/2` 推出 `i < n` 与 `n-1-i < n`，两个越界检查都折成真；
    /// 与 `n/2` 无关的 `i < m` 留下
    /// crc32fast update_fast_16：外层 while len >= 64，里层 for _ in 0..4 { 读 block[3]（len > 3）; len -= 16（len > 15） }：
    /// 里层循环头的归纳事实 len = len0 − 16·k、len0 ≥ 64、k < 4 推出 len ≥ 16，两处越界检查都折成真
    #[test]
    fn induction_len_minus_16k(fl: Flags, ) {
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
    fn reverse_bounds(fl: Flags, ) {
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
    fn range_facts(fl: Flags, ) {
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
    fn scaled_index(fl: Flags, ) {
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
}
