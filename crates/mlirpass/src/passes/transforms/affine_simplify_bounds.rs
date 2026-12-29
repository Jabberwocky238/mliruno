//! `AffineSimplifyWithBounds`：用基数乘积相等化简 `affine.delinearize_index` / `affine.linearize_index` 对（MLIR 的
//! `-affine-simplify-with-bounds`，`SimplifyAffineWithBounds.cpp`），贪心驱动同规范化（折叠、区域化简）。
//!
//! 规则 `DelinearizeOfLinearize`（上游 `SimplifyDelinearizeOfLinearizeDisjoint`）：`delinearize_index` 的输入来自
//! `disjoint` 的 `linearize_index` 时，从两边基数的末尾往前配对——
//! - 多对一：linearize 末尾连续 k 个基数之积 = delinearize 的一个基数，这 k 个输入重新 `linearize_index disjoint`；
//! - 一对多：反过来，这一个输入 `delinearize_index` 成 k 个（带外界）；k = 1 时直接用那个输入。
//!
//! 配不上就停。剩下的前缀（若 delinearize 还有没配上的基数）另做一对 linearize / delinearize；若 delinearize 的基数全配上、
//! 又没有外界，最外一个结果是剩下的输入（没有剩下的为 0，一个就是它，多个再 linearize）。
//!
//! 乘积相等的判定比上游的 `ValueBoundsConstraintSet::areEqual` 保守：两边各展开成"常量 × 值的多重集"后相同才算相等。
//! 展开时看穿 `arith.constant`、`arith.muli`，以及结果只是乘积的 `affine.apply`；别的 `affine.apply` 按（map, 操作数）比。上游另有化简 `affine.for` 上下界 map
//! 的规则（要用值的上下界比较），这里没做。

use functable::MultiThreadExecutor;
use mlircontext::{At, AttrTrait};
use crate::consts::IrBuild;
use alloc::string::{String, ToString};
use alloc::vec;
use alloc::vec::Vec;

use mlircontext::{OpId, Ty, ValueId};
use mlirformat::{AffineBin as Bin, AffineExpr, AffineMap};
use mlircontext::Def;
use mlirformat::dialects::{affine, arith};
use mlircontext::StaticSingleAssignment;

use super::Canonicalize;
use crate::passes::affine_apply::Ofr;
use crate::{Pass, PassCx, PassError, Rewriter, Rule, RuleTable};

/// 用基数乘积相等化简 delinearize / linearize 对
pub struct AffineSimplifyWithBounds {
    driver: Canonicalize,
}

impl Default for AffineSimplifyWithBounds {
    fn default() -> Self {
        let mut rules = RuleTable::new();
        rules.add(DelinearizeOfLinearize);
        let mut driver = Canonicalize::new();
        *driver.rules_mut() = rules;
        Self { driver }
    }
}

impl AffineSimplifyWithBounds {
    pub fn new() -> Self {
        Self::default()
    }
}

impl Pass for AffineSimplifyWithBounds {
    fn name(&self) -> &str {
        "affine-simplify-with-bounds"
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, root: OpId, exec: &MultiThreadExecutor) -> Result<(), PassError> {
        self.driver.run(cx, ssa, root, exec)
    }
}

/// 乘积里不再展开的因子：值本身；或不是纯乘积的 `affine.apply`，按（map, 操作数）比（同一算式算两遍也认作相等）
#[derive(PartialEq, Eq, PartialOrd, Ord)]
enum Leaf {
    Value(ValueId),
    Apply(String, Vec<ValueId>),
}

/// 乘积：常量 × 因子（排好序的多重集）
#[derive(PartialEq, Eq)]
struct Product {
    c: i64,
    vals: Vec<Leaf>,
}

impl Product {
    fn one() -> Self {
        Self { c: 1, vals: Vec::new() }
    }

    fn mul_const(&mut self, k: i64) -> Option<()> {
        self.c = self.c.checked_mul(k)?;
        Some(())
    }

    fn mul(&mut self, rw: &Rewriter<'_, '_>, x: Ofr, depth: u32) -> Option<()> {
        match x {
            Ofr::C(k) => self.mul_const(k),
            Ofr::V(v) => self.mul_value(rw, v, depth),
        }
    }

    /// 乘上值 `v`：常量、`arith.muli`、只是乘积的 `affine.apply` 展开，其余当一个因子
    fn mul_value(&mut self, rw: &Rewriter<'_, '_>, v: ValueId, depth: u32) -> Option<()> {
        let ctx = rw.ctx();
        if let Some(k) = rw.behaviors().fold().constant_of(rw.ctx(), rw.ssa(), v).and_then(|c| c.scalar_i64()) {
            return self.mul_const(k);
        }
        if depth < 8
            && let Def::Result(o, 0) = rw.ssa().value(v).def()
        {
            if let Some(m) = rw.ssa().op(o).get::<arith::MulI>() {
                self.mul_value(rw, m.lhs, depth + 1)?;
                return self.mul_value(rw, m.rhs, depth + 1);
            }
            if let Some(a) = rw.ssa().op(o).get::<affine::ApplyOp>()
                && let Some(map) = AffineMap::of(a.map, ctx)
                && let [e] = map.results.as_slice()
            {
                if is_product(e) {
                    return self.mul_expr(rw, e, &map, &a.map_operands, depth + 1);
                }
                self.vals.push(Leaf::Apply(map.to_string(), a.map_operands.clone()));
                self.vals.sort_unstable();
                return Some(());
            }
        }
        self.vals.push(Leaf::Value(v));
        self.vals.sort_unstable();
        Some(())
    }

    fn mul_expr(&mut self, rw: &Rewriter<'_, '_>, e: &AffineExpr, map: &AffineMap, operands: &[ValueId], depth: u32) -> Option<()> {
        match e {
            AffineExpr::Const(k) => self.mul_const(*k),
            AffineExpr::Dim(i) => self.mul_value(rw, *operands.get(*i as usize)?, depth),
            AffineExpr::Sym(i) => self.mul_value(rw, *operands.get((map.dims + *i) as usize)?, depth),
            AffineExpr::Bin(Bin::Mul, a, b) => {
                self.mul_expr(rw, a, map, operands, depth)?;
                self.mul_expr(rw, b, map, operands, depth)
            }
            AffineExpr::Bin(..) => None,
        }
    }
}

/// 只由乘法、常量、维度、符号组成
fn is_product(e: &AffineExpr) -> bool {
    match e {
        AffineExpr::Const(_) | AffineExpr::Dim(_) | AffineExpr::Sym(_) => true,
        AffineExpr::Bin(Bin::Mul, a, b) => is_product(a) && is_product(b),
        AffineExpr::Bin(..) => false,
    }
}

fn product(rw: &Rewriter<'_, '_>, xs: &[Ofr]) -> Option<Product> {
    let mut p = Product::one();
    for &x in xs {
        p.mul(rw, x, 0)?;
    }
    Some(p)
}

/// 上游 `tryMatchProduct`：`rhs` 末尾（去掉已配的 `rhs_tail` 个）的那一个基数，等于 `lhs` 末尾（去掉 `lhs_tail` 个）连续
/// 几个之积时，返回个数
fn match_product(rw: &Rewriter<'_, '_>, lhs: &[Ofr], lhs_tail: usize, rhs: &[Ofr], rhs_tail: usize) -> Option<usize> {
    let want = product(rw, &[rhs[rhs.len() - rhs_tail - 1]])?;
    let end = lhs.len() - lhs_tail;
    (1..=end).find(|&k| product(rw, &lhs[end - k..end]).is_some_and(|p| p == want))
}

fn linearize(rw: &mut Rewriter<'_, '_>, inputs: &[ValueId], basis: &[Ofr], disjoint: bool, at: OpId) -> ValueId {
    let ctx = rw.ctx();
    let (dynamic_basis, static_basis) = Ofr::split(ctx, basis);
    rw.create_value(&affine::LinearizeIndexOp { multi_index: inputs.to_vec(), dynamic_basis, static_basis, disjoint, linear_index: Ty::INDEX, ..Default::default() }, at)
}

/// `delinearize_index`；`outer`：带外界（结果个数 = 基数个数，否则多一个）
fn delinearize(rw: &mut Rewriter<'_, '_>, input: ValueId, basis: &[Ofr], outer: bool, at: OpId) -> Vec<ValueId> {
    let ctx = rw.ctx();
    let (dynamic_basis, static_basis) = Ofr::split(ctx, basis);
    let n = basis.len() + usize::from(!outer);
    let o = rw.create(&affine::DelinearizeIndexOp { linear_index: input, dynamic_basis, static_basis, multi_index: vec![Ty::INDEX; n], ..Default::default() }, at);
    rw.ssa().op(o).results().to_vec()
}

/// 上游 `SimplifyDelinearizeOfLinearizeDisjoint`
struct DelinearizeOfLinearize;

impl<'a> Rule<'a> for DelinearizeOfLinearize {
    type Root = affine::DelinearizeIndexOp;

    fn rewrite(&self, d: &affine::DelinearizeIndexOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let Def::Result(lop, _) = rw.ssa().value(d.linear_index).def() else { return false };
        let Some(l) = rw.ssa().op(lop).get::<affine::LinearizeIndexOp>() else { return false };
        if !l.disjoint {
            return false;
        }
        let lin_basis = Ofr::mixed_attr(ctx, l.static_basis, &l.dynamic_basis);
        let delin_basis = Ofr::mixed_attr(ctx, d.static_basis, &d.dynamic_basis);
        let inputs = l.multi_index.clone();
        let outer = delin_basis.len() == d.multi_index.len();
        if inputs.len() < lin_basis.len() {
            return false;
        }
        let (mut lin_tail, mut delin_tail) = (0, 0);
        let mut groups: Vec<(usize, usize)> = Vec::new();
        while lin_tail < lin_basis.len() && delin_tail < delin_basis.len() {
            if let Some(k) = match_product(rw, &lin_basis, lin_tail, &delin_basis, delin_tail) {
                groups.push((k, 1));
                lin_tail += k;
                delin_tail += 1;
                continue;
            }
            if let Some(k) = match_product(rw, &delin_basis, delin_tail, &lin_basis, lin_tail) {
                groups.push((1, k));
                delin_tail += k;
                lin_tail += 1;
                continue;
            }
            break;
        }
        if groups.is_empty() {
            return false;
        }
        let mut results: Vec<ValueId> = Vec::new();
        let rest_inputs = &inputs[..inputs.len() - lin_tail];
        let rest_lin = &lin_basis[..lin_basis.len() - lin_tail];
        if delin_tail < delin_basis.len() {
            let lin = linearize(rw, rest_inputs, rest_lin, l.disjoint, op);
            results.extend(delinearize(rw, lin, &delin_basis[..delin_basis.len() - delin_tail], outer, op));
        } else if !outer {
            match rest_inputs {
                [] => results.push(rw.index_const(ctx, 0, At::Before(op))),
                [x] => results.push(*x),
                _ => results.push(linearize(rw, rest_inputs, rest_lin, l.disjoint, op)),
            }
        }
        let mut in_at = inputs.len() - lin_tail;
        let mut lin_at = lin_basis.len() - lin_tail;
        let mut delin_at = delin_basis.len() - delin_tail;
        for &(lc, dc) in groups.iter().rev() {
            if lc == 1 && dc == 1 {
                results.push(inputs[in_at]);
            } else if lc > 1 {
                results.push(linearize(rw, &inputs[in_at..in_at + lc], &lin_basis[lin_at..lin_at + lc], true, op));
            } else {
                results.extend(delinearize(rw, inputs[in_at], &delin_basis[delin_at..delin_at + dc], true, op));
            }
            in_at += lc;
            lin_at += lc;
            delin_at += dc;
        }
        rw.replace(op, &results);
        true
    }
}
