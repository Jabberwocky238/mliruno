//! 把产生操作数的 `affine.apply` 合并进映射，并规范化映射与操作数（上游 `AffineOps.cpp` 的
//! `foldAttributesIntoMap`、`composeAffineMapAndOperands`、`replaceDimOrSym`、`canonicalizeMapAndOperands`）。
//!
//! 还没做：`replaceDimOrSym` 里由 `affine.delinearize_index` 的结果反推线性下标的那一支
//! （`replaceAffineDelinearizeIndexInverseExpression`），遇到时照常当作普通操作数。

use alloc::vec::Vec;

use mlircontext::{Context, ValueId, AttrTrait};
use mlirformat::{AffineExpr, AffineMap};
use mlircontext::StaticSingleAssignment;
use mlirformat::dialects::affine;

use super::Ofr;
use crate::analysis::AffineValidity;
use crate::Behaviors;

/// 只读：借用 IR 算出合并、规范化后的（映射，操作数）
pub(crate) struct MapComposer<'c, 's, 'a> {
    ssa: &'s StaticSingleAssignment<'a>,
    valid: AffineValidity<'c, 's, 'a>,
}

impl<'c, 's, 'a> MapComposer<'c, 's, 'a> {
    pub(crate) fn new(ctx: &'c Context, dialects: &'c mlirformat::Dialects, ssa: &'s StaticSingleAssignment<'a>, behaviors: &'c Behaviors) -> Self {
        Self { ssa, valid: AffineValidity::new(ctx, dialects, ssa, behaviors) }
    }

    /// 上游 `getAsOpFoldResult`：常量取常量
    pub(crate) fn ofr(&self, v: ValueId) -> Ofr {
        match self.valid.constant(v) {
            Some(c) => Ofr::C(c),
            None => Ofr::V(v),
        }
    }

    /// 上游 `foldAttributesIntoMap`：常量操作数代进映射，返回新映射与剩下的值
    pub(crate) fn fold_attributes(map: &AffineMap, operands: &[Ofr]) -> (AffineMap, Vec<ValueId>) {
        let mut rest = Vec::new();
        let repl = |range: core::ops::Range<usize>, sym: bool, rest: &mut Vec<ValueId>| {
            let mut n = 0u32;
            let out: Vec<AffineExpr> = range
                .map(|i| match operands[i] {
                    Ofr::C(c) => AffineExpr::Const(c),
                    Ofr::V(v) => {
                        rest.push(v);
                        n += 1;
                        if sym { AffineExpr::Sym(n - 1) } else { AffineExpr::Dim(n - 1) }
                    }
                })
                .collect();
            (out, n)
        };
        let nd = map.dims as usize;
        let (dims, n_dims) = repl(0..nd, false, &mut rest);
        let (syms, n_syms) = repl(nd..nd + map.syms as usize, true, &mut rest);
        (map.replace(&dims, &syms, n_dims, n_syms), rest)
    }

    /// 上游 `fullyComposeAffineMapAndOperands`
    pub(crate) fn fully_compose(&self, ctx: &Context, map: &mut AffineMap, operands: &mut Vec<ValueId>) {
        while operands.iter().any(|&v| self.apply_of(v).is_some()) {
            self.compose(ctx, map, operands);
        }
    }

    /// 上游 `AffineValueMap::difference`：逐结果 `a - b`，操作数合并后再合并、规范化、化简
    pub(crate) fn difference(&self, ctx: &Context, a: (&AffineMap, &[ValueId]), b: (&AffineMap, &[ValueId])) -> (AffineMap, Vec<ValueId>) {
        let ((am, ao), (bm, bo)) = (a, b);
        let (ad, bd) = (am.dims as usize, bm.dims as usize);
        let mut operands: Vec<ValueId> = ao[..ad].iter().chain(&bo[..bd]).chain(&ao[ad..]).chain(&bo[bd..]).copied().collect();
        let shifted = bm.shifted(am.dims, am.syms);
        let results = am.results.iter().zip(&shifted.results).map(|(x, y)| x.clone().sub(y.clone())).collect();
        let mut map = AffineMap { dims: shifted.dims, syms: shifted.syms, results };
        self.fully_compose(ctx, &mut map, &mut operands);
        self.canonicalize(ctx, &mut map, &mut operands);
        (map.simplified(), operands)
    }

    fn apply_of(&self, v: ValueId) -> Option<affine::ApplyOp> {
        self.ssa.value(v).defining_op().and_then(|d| self.ssa.op(d).get::<affine::ApplyOp>())
    }

    /// 上游 `composeAffineMapAndOperands`
    pub(crate) fn compose(&self, ctx: &Context, map: &mut AffineMap, operands: &mut Vec<ValueId>) {
        if map.results.is_empty() {
            self.canonicalize(ctx, map, operands);
            *map = map.simplified();
            return;
        }
        let nd = map.dims as usize;
        let mut dims: Vec<Option<ValueId>> = operands[..nd].iter().map(|&v| Some(v)).collect();
        let mut syms: Vec<Option<ValueId>> = operands[nd..].iter().map(|&v| Some(v)).collect();
        loop {
            let changed = (0..dims.len() + syms.len()).any(|pos| self.replace_dim_or_sym(ctx, map, pos, &mut dims, &mut syms));
            if !changed {
                break;
            }
        }
        operands.clear();
        let renumber = |xs: &[Option<ValueId>], sym: bool, operands: &mut Vec<ValueId>| {
            let mut n = 0u32;
            let out: Vec<AffineExpr> = xs
                .iter()
                .map(|x| match x {
                    None => AffineExpr::Const(0),
                    Some(v) => {
                        operands.push(*v);
                        n += 1;
                        if sym { AffineExpr::Sym(n - 1) } else { AffineExpr::Dim(n - 1) }
                    }
                })
                .collect();
            (out, n)
        };
        let (dr, n_dims) = renumber(&dims, false, operands);
        let (sr, n_syms) = renumber(&syms, true, operands);
        *map = map.replace(&dr, &sr, n_dims, n_syms);
        self.canonicalize(ctx, map, operands);
        *map = map.simplified();
    }

    /// 上游 `replaceDimOrSym`：第 `pos` 个维 / 符号来自 `affine.apply` 时把它的表达式代进来，
    /// 它的操作数接到维 / 符号列表末尾
    fn replace_dim_or_sym(&self, ctx: &Context, map: &mut AffineMap, pos: usize, dims: &mut Vec<Option<ValueId>>, syms: &mut Vec<Option<ValueId>>) -> bool {
        let is_dim = pos < dims.len();
        let p = if is_dim { pos } else { pos - dims.len() };
        let slot = if is_dim { &mut dims[p] } else { &mut syms[p] };
        let Some(v) = *slot else { return false };
        let Some(apply) = self.apply_of(v) else { return false };
        let Some(mut inner) = AffineMap::of(apply.map, ctx) else { return false };
        if inner.results.len() != 1 {
            return false;
        }
        *slot = None;
        let mut inner_ops = apply.map_operands.clone();
        self.canonicalize(ctx, &mut inner, &mut inner_ops);
        let replacement = inner.shifted(dims.len() as u32, syms.len() as u32).results.swap_remove(0);
        let k = inner.dims as usize;
        dims.extend(inner_ops[..k].iter().map(|&v| Some(v)));
        syms.extend(inner_ops[k..].iter().map(|&v| Some(v)));
        let from = if is_dim { AffineExpr::Dim(p as u32) } else { AffineExpr::Sym(p as u32) };
        *map = map.replace_expr(&from, &replacement, dims.len() as u32, syms.len() as u32);
        true
    }

    /// 上游 `canonicalizeMapAndOperands`：能作符号的维提成符号、只能作维的符号降成维，
    /// 去掉没用到的与重复的操作数，常量符号代进映射
    pub(crate) fn canonicalize(&self, ctx: &Context, map: &mut AffineMap, operands: &mut Vec<ValueId>) {
        if operands.is_empty() {
            return;
        }
        self.promote_symbols(ctx, map, operands);
        self.demote_dims(ctx, map, operands);
        let (nd, ns) = (map.dims as usize, map.syms as usize);
        let mut used_dims = alloc::vec![false; nd];
        let mut used_syms = alloc::vec![false; ns];
        for r in &map.results {
            r.walk(&mut |e| match e {
                AffineExpr::Dim(d) => used_dims[*d as usize] = true,
                AffineExpr::Sym(s) => used_syms[*s as usize] = true,
                _ => {}
            });
        }
        let mut result = Vec::with_capacity(operands.len());
        let mut seen: Vec<(ValueId, AffineExpr)> = Vec::new();
        let mut dim_remap = alloc::vec![AffineExpr::Const(0); nd];
        let mut next_dim = 0u32;
        for i in (0..nd).filter(|&i| used_dims[i]) {
            let v = operands[i];
            dim_remap[i] = match seen.iter().find(|(s, _)| *s == v) {
                Some((_, e)) => e.clone(),
                None => {
                    let e = AffineExpr::Dim(next_dim);
                    next_dim += 1;
                    result.push(v);
                    seen.push((v, e.clone()));
                    e
                }
            };
        }
        seen.clear();
        let mut sym_remap = alloc::vec![AffineExpr::Const(0); ns];
        let mut next_sym = 0u32;
        for i in (0..ns).filter(|&i| used_syms[i]) {
            let v = operands[nd + i];
            if let Some(c) = self.valid.constant(v) {
                sym_remap[i] = AffineExpr::Const(c);
                continue;
            }
            sym_remap[i] = match seen.iter().find(|(s, _)| *s == v) {
                Some((_, e)) => e.clone(),
                None => {
                    let e = AffineExpr::Sym(next_sym);
                    next_sym += 1;
                    result.push(v);
                    seen.push((v, e.clone()));
                    e
                }
            };
        }
        *map = map.replace(&dim_remap, &sym_remap, next_dim, next_sym);
        *operands = result;
    }

    /// 上游 `canonicalizePromotedSymbols`：能作符号的维改成符号（接在原有符号后面）
    fn promote_symbols(&self, ctx: &Context, map: &mut AffineMap, operands: &mut Vec<ValueId>) {
        let (nd, old_syms) = (map.dims as usize, map.syms);
        let mut result = Vec::with_capacity(operands.len());
        let mut promoted = Vec::new();
        let mut next_dim = 0u32;
        let mut remap = Vec::with_capacity(nd);
        for &v in &operands[..nd] {
            if self.valid.is_valid_symbol(ctx, v) {
                remap.push(AffineExpr::Sym(old_syms + promoted.len() as u32));
                promoted.push(v);
            } else {
                remap.push(AffineExpr::Dim(next_dim));
                next_dim += 1;
                result.push(v);
            }
        }
        result.extend_from_slice(&operands[nd..]);
        let n_syms = old_syms + promoted.len() as u32;
        result.extend(promoted);
        *map = map.replace(&remap, &[], next_dim, n_syms);
        *operands = result;
    }

    /// 上游 `legalizeDemotedDims`：只能作维（不能作符号）的符号改成维（接在原有维后面）
    fn demote_dims(&self, ctx: &Context, map: &mut AffineMap, operands: &mut Vec<ValueId>) {
        let (old_dims, ns) = (map.dims, map.syms as usize);
        let nd = old_dims as usize;
        let mut demoted = Vec::new();
        let mut sym_ops = Vec::with_capacity(ns);
        let mut next_sym = 0u32;
        let mut remap = Vec::with_capacity(ns);
        for &v in &operands[nd..] {
            if self.valid.is_valid_dim(ctx, v) && !self.valid.is_valid_symbol(ctx, v) {
                remap.push(AffineExpr::Dim(old_dims + demoted.len() as u32));
                demoted.push(v);
            } else {
                remap.push(AffineExpr::Sym(next_sym));
                next_sym += 1;
                sym_ops.push(v);
            }
        }
        let mut result: Vec<ValueId> = operands[..nd].to_vec();
        let n_dims = old_dims + demoted.len() as u32;
        result.extend(demoted);
        result.extend(sym_ops);
        let dims: Vec<AffineExpr> = (0..old_dims).map(AffineExpr::Dim).collect();
        *map = map.replace(&dims, &remap, n_dims, next_sym);
        *operands = result;
    }

    /// 上游 `makeComposedFoldedAffineApply` 中建 op 之前的部分：代入常量、合并、规范化，能折叠时给出结果，
    /// 否则给出要建的（映射，操作数）；`operands` 多出的部分不用
    pub(crate) fn composed(&self, ctx: &Context, map: &AffineMap, operands: &[Ofr]) -> Result<Ofr, (AffineMap, Vec<ValueId>)> {
        let n = (map.dims + map.syms) as usize;
        let (mut map, mut values) = Self::fold_attributes(map, &operands[..n]);
        self.compose(ctx, &mut map, &mut values);
        match self.fold(&map, &values) {
            Some(r) => Ok(r),
            None => Err((map, values)),
        }
    }

    /// 上游 `AffineApplyOp::fold`（单结果映射）：结果就是某个维 / 符号时取该操作数；操作数代入后是常量时取常量
    pub(crate) fn fold(&self, map: &AffineMap, operands: &[ValueId]) -> Option<Ofr> {
        let [expr] = &map.results[..] else { return None };
        match expr {
            AffineExpr::Dim(d) => return operands.get(*d as usize).map(|&v| Ofr::V(v)),
            AffineExpr::Sym(s) => return operands.get((map.dims + s) as usize).map(|&v| Ofr::V(v)),
            _ => {}
        }
        let consts: Vec<Option<i64>> = operands.iter().map(|&v| self.valid.constant(v)).collect();
        map.constant_fold(&consts).ok()??.first().map(|&c| Ofr::C(c))
    }
}
