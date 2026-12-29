//! 建合并、折叠后的 `affine.apply`（上游 `makeComposedAffineApply` / `makeComposedFoldedAffineApply`），
//! 以及基于它的下标线性化 / 反线性化（上游 `Affine/Utils/Utils.cpp` 的 `linearizeIndex` / `delinearizeIndex`）。

use alloc::vec::Vec;

use mlircontext::{Attr, AttrData, OpId, Ty, TypeData, ValueId, Context, AttrTrait};
use mlirformat::{AffineExpr, AffineMap, ApInt, Const};
use mlirformat::dialects::{affine, arith};

use super::{MapComposer, Ofr};
use crate::Rewriter;

/// 在 `before` 之前建 op
pub(crate) struct ComposedApply<'r, 's, 'a> {
    rw: &'r mut Rewriter<'s, 'a>,
    before: OpId,
}

impl<'r, 's, 'a> ComposedApply<'r, 's, 'a> {
    pub(crate) fn new(rw: &'r mut Rewriter<'s, 'a>, before: OpId) -> Self {
        Self { rw, before }
    }

    pub(crate) fn rw(&mut self) -> &mut Rewriter<'s, 'a> {
        self.rw
    }

    /// 插入点：在这个 op 之前
    pub(crate) fn before(&self) -> OpId {
        self.before
    }

    pub(crate) fn composer(&self) -> MapComposer<'_, '_, 'a> {
        MapComposer::new(self.rw.ctx(), self.rw.dialects(), self.rw.ssa(), self.rw.behaviors())
    }

    /// 上游 `AffineMap::inferFromExprList`：维、符号个数取表达式里出现的最大位置 + 1
    pub(crate) fn infer(expr: AffineExpr) -> AffineMap {
        let (mut nd, mut ns) = (0u32, 0u32);
        expr.walk(&mut |e| match e {
            AffineExpr::Dim(d) => nd = nd.max(d + 1),
            AffineExpr::Sym(s) => ns = ns.max(s + 1),
            _ => {}
        });
        AffineMap { dims: nd, syms: ns, results: alloc::vec![expr] }
    }

    fn create_apply(&mut self, ctx: &Context, map: AffineMap, operands: Vec<ValueId>) -> ValueId {
        let o = self.rw.create(&affine::ApplyOp { map: map.attr(ctx), map_operands: operands, result: Ty::INDEX, ..Default::default() }, self.before);
        self.rw.ssa().op(o).results()[0]
    }

    /// 上游 `makeComposedAffineApply`：总是建 op
    pub(crate) fn apply_op(&mut self, ctx: &Context, map: &AffineMap, operands: &[Ofr]) -> ValueId {
        let n = (map.dims + map.syms) as usize;
        let (mut map, mut values) = MapComposer::fold_attributes(map, &operands[..n]);
        self.composer().compose(ctx, &mut map, &mut values);
        self.create_apply(ctx, map, values)
    }

    /// 上游 `makeComposedFoldedAffineApply`：能折叠时不建 op
    pub(crate) fn apply(&mut self, ctx: &Context, map: &AffineMap, operands: &[Ofr]) -> Ofr {
        match self.composer().composed(ctx, map, operands) {
            Ok(r) => r,
            Err((map, values)) => Ofr::V(self.create_apply(ctx, map, values)),
        }
    }

    /// 上游 `makeComposedFoldedAffineMax`：合并、规范化后各结果都是常量时取最大值，否则建 `affine.max`
    pub(crate) fn max(&mut self, ctx: &Context, map: &AffineMap, operands: &[Ofr]) -> Ofr {
        let n = (map.dims + map.syms) as usize;
        let (mut map, mut values) = MapComposer::fold_attributes(map, &operands[..n]);
        let composer = self.composer();
        composer.compose(ctx, &mut map, &mut values);
        let consts: Vec<Option<i64>> = values.iter().map(|&v| match composer.ofr(v) {
            Ofr::C(c) => Some(c),
            Ofr::V(_) => None,
        }).collect();
        if let Ok(Some(rs)) = map.constant_fold(&consts)
            && let Some(&m) = rs.iter().max()
        {
            return Ofr::C(m);
        }
        let o = self.rw.create(&affine::MaxOp { map: map.attr(ctx), operands: values, result: Ty::INDEX, ..Default::default() }, self.before);
        Ofr::V(self.rw.ssa().op(o).results()[0])
    }

    /// 上游 `getValueOrCreateConstantIndexOp`
    pub(crate) fn value(&mut self, ctx: &Context, x: Ofr) -> ValueId {
        match x {
            Ofr::V(v) => v,
            Ofr::C(c) => {
                let value = Const::int(ApInt::new(64, i128::from(c)), Ty::INDEX).into_attr(ctx);
                let o = self.rw.create(&arith::Constant { value, result: Ty::INDEX, ..Default::default() }, self.before);
                self.rw.ssa().op(o).results()[0]
            }
        }
    }

    /// 上游 `delinearizeIndex(.., ArrayRef<OpFoldResult> basis, hasOuterBound)`
    pub(crate) fn delinearize(&mut self, ctx: &Context, linear: ValueId, basis: &[Ofr], has_outer_bound: bool) -> Vec<ValueId> {
        let basis = if has_outer_bound { &basis[1..] } else { basis };
        let mul = Self::infer(AffineExpr::Sym(0).mul(AffineExpr::Sym(1)));
        // 除数从内到外
        let mut divisors = Vec::with_capacity(basis.len());
        let mut prod = Ofr::C(1);
        for &e in basis.iter().rev() {
            prod = self.apply(ctx, &mul, &[e, prod]);
            divisors.push(self.value(ctx, prod));
        }
        let div = Self::infer(AffineExpr::Dim(0).floor_div(AffineExpr::Dim(1)));
        let rem = Self::infer(AffineExpr::Dim(0).modulo(AffineExpr::Dim(1)));
        let mut results = Vec::with_capacity(divisors.len() + 1);
        let mut residual = linear;
        for &d in divisors.iter().rev() {
            // 上游 `getDivMod`
            results.push(self.apply_op(ctx, &div, &[Ofr::V(residual), Ofr::V(d)]));
            residual = self.apply_op(ctx, &rem, &[Ofr::V(residual), Ofr::V(d)]);
        }
        results.push(residual);
        results
    }

    /// 上游 `linearizeIndex(.., multiIndex, basis)`：`basis` 可以少最外一维
    pub(crate) fn linearize(&mut self, ctx: &Context, multi: &[Ofr], basis: &[Ofr]) -> Ofr {
        let mut sizes = Vec::with_capacity(multi.len());
        if multi.len() == basis.len() + 1 {
            sizes.push(AffineExpr::Const(1));
        }
        sizes.extend((0..basis.len() as u32).map(AffineExpr::Sym));
        // 上游 `computeSuffixProduct`
        let mut strides = alloc::vec![AffineExpr::Const(1); sizes.len()];
        for r in (0..sizes.len().saturating_sub(1)).rev() {
            strides[r] = strides[r + 1].clone().mul(sizes[r + 1].clone());
        }
        let strides: Vec<Ofr> = strides.into_iter().map(|e| self.apply(ctx, &Self::infer(e), basis)).collect();
        // 上游 `computeLinearIndex(0, strides, multi)`：s0 + Σ s(2i+1) * s(2i+2)
        let mut expr = AffineExpr::Sym(0);
        let mut values = alloc::vec![Ofr::C(0)];
        for (i, (&s, &x)) in strides.iter().zip(multi).enumerate() {
            let k = 1 + 2 * i as u32;
            expr = expr.add(AffineExpr::Sym(k).mul(AffineExpr::Sym(k + 1)));
            values.push(x);
            values.push(s);
        }
        self.apply(ctx, &Self::infer(expr), &values)
    }
}
