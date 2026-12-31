//! affine 方言的规范化规则（MLIR `AffineOps.cpp` 的 `getCanonicalizationPatterns`）。
//!
//! - `linearize_index`：最前面的下标是常量 0 时去掉它（有外界时连同最外层的基）；只剩一个下标时就是它
//!   （`DropLinearizeLeadingZero`）。
//! - `load` / `store` / `vector_load` / `vector_store`：下标来自 `affine.apply` 的合并进映射，常量下标代进映射，
//!   合法的符号提升成符号，去重、去掉用不到的操作数（`SimplifyAffineOp`）。
//! - `for`：上下界的映射与操作数规范化（常量代进映射、能作符号的维改成符号，同上游 `AffineForOp::fold` 的
//!   `canonicalizeLoopBounds`）；界全是常量时下界取最大、上界取最小，折成单个常量（`foldLoopBounds`）（`SimplifyAffineFor`）。

use crate::consts::CtxBuild;
use alloc::vec::Vec;

use mlircontext::{Attr, OpId, ValueId, AttrTrait};
use mlirformat::{AffineExpr, AffineMap, Shaped, Const};
use mlirformat::dialects::{affine, arith};

use crate::behaviors::MapComposer;

use super::{RuleRewriter, Rule, RuleTable};

pub(super) fn register(t: &mut RuleTable) {
    t.add(DropLinearizeLeadingZero);
    t.add(SimplifyAffineLoad);
    t.add(SimplifyAffineStore);
    t.add(SimplifyAffineVectorLoad);
    t.add(SimplifyAffineVectorStore);
    t.add(SimplifyAffineFor);
}

/// MLIR `SimplifyAffineOp` 的公共部分：合并、规范化（映射，下标）；没有变化时为 `None`
fn simplify_map(rw: &RuleRewriter<'_, '_>, map: Attr, indices: &[ValueId]) -> Option<(Attr, Vec<ValueId>)> {
    let ctx = rw.ctx();
    let old = AffineMap::of(map, ctx)?;
    let mut m = old.clone();
    let mut ops = indices.to_vec();
    let composer = MapComposer::new(rw.ctx(), rw.dialects(), rw.ssa(), rw.behaviors());
    composer.fully_compose(ctx, &mut m, &mut ops);
    composer.canonicalize(ctx, &mut m, &mut ops);
    let m = m.simplified();
    if m == old && ops == indices {
        return None;
    }
    Some((m.attr(ctx), ops))
}

/// MLIR `SimplifyAffineOp<AffineLoadOp>`
struct SimplifyAffineLoad;

impl<'a> Rule<'a> for SimplifyAffineLoad {
    type Root = affine::LoadOp;

    fn rewrite(&self, l: &affine::LoadOp, op: OpId, rw: &mut RuleRewriter<'_, 'a>) -> bool {
        let Some((map, indices)) = simplify_map(rw, l.map, &l.indices) else { return false };
        rw.update(op, &affine::LoadOp { map, indices, ..l.clone() })
    }
}

/// MLIR `SimplifyAffineOp<AffineStoreOp>`
struct SimplifyAffineStore;

impl<'a> Rule<'a> for SimplifyAffineStore {
    type Root = affine::StoreOp;

    fn rewrite(&self, s: &affine::StoreOp, op: OpId, rw: &mut RuleRewriter<'_, 'a>) -> bool {
        let Some((map, indices)) = simplify_map(rw, s.map, &s.indices) else { return false };
        rw.update(op, &affine::StoreOp { map, indices, ..s.clone() })
    }
}

/// MLIR `SimplifyAffineOp<AffineVectorLoadOp>`
struct SimplifyAffineVectorLoad;

impl<'a> Rule<'a> for SimplifyAffineVectorLoad {
    type Root = affine::VectorLoadOp;

    fn rewrite(&self, l: &affine::VectorLoadOp, op: OpId, rw: &mut RuleRewriter<'_, 'a>) -> bool {
        let Some((map, indices)) = simplify_map(rw, l.map, &l.indices) else { return false };
        rw.update(op, &affine::VectorLoadOp { map, indices, ..l.clone() })
    }
}

/// MLIR `SimplifyAffineOp<AffineVectorStoreOp>`
struct SimplifyAffineVectorStore;

impl<'a> Rule<'a> for SimplifyAffineVectorStore {
    type Root = affine::VectorStoreOp;

    fn rewrite(&self, s: &affine::VectorStoreOp, op: OpId, rw: &mut RuleRewriter<'_, 'a>) -> bool {
        let Some((map, indices)) = simplify_map(rw, s.map, &s.indices) else { return false };
        rw.update(op, &affine::VectorStoreOp { map, indices, ..s.clone() })
    }
}

/// MLIR `DropLinearizeLeadingZero`
struct DropLinearizeLeadingZero;

impl<'a> Rule<'a> for DropLinearizeLeadingZero {
    type Root = affine::LinearizeIndexOp;

    fn rewrite(&self, l: &affine::LinearizeIndexOp, op: OpId, rw: &mut RuleRewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let Some(&lead) = l.multi_index.first() else { return false };
        let zero = rw.ssa().value(lead).defining::<arith::Constant>().is_some_and(|c| ctx.attr_data(c.value).as_i64() == Some(0));
        if !zero {
            return false;
        }
        if l.multi_index.len() == 1 {
            rw.replace(op, &[lead]);
            return true;
        }
        let Some(mut basis) = Const::ints_of(ctx, l.static_basis) else { return false };
        let mut dynamic = l.dynamic_basis.clone();
        // 有外界（基与下标一样多）时最外层的基随下标一起去掉
        if basis.len() == l.multi_index.len() {
            if basis.remove(0) == Shaped::DYNAMIC && !dynamic.is_empty() {
                dynamic.remove(0);
            }
        }
        let new = affine::LinearizeIndexOp {
            multi_index: l.multi_index[1..].to_vec(),
            dynamic_basis: dynamic,
            static_basis: ctx.dense_i64(&basis),
            ..l.clone()
        };
        rw.replace_with(op, &new)
    }
}

/// 循环界规范化后的（映射，操作数）；`lower` 为下界（常量界取最大，上界取最小）。没有变化时为 `None`
fn simplify_bound(rw: &RuleRewriter<'_, '_>, map: Attr, operands: &[ValueId], lower: bool) -> Option<(Attr, Vec<ValueId>)> {
    let ctx = rw.ctx();
    let old = AffineMap::of(map, ctx)?;
    let mut m = old.clone();
    let mut ops = operands.to_vec();
    MapComposer::new(rw.ctx(), rw.dialects(), rw.ssa(), rw.behaviors()).canonicalize(ctx, &mut m, &mut ops);
    let mut m = m.simplified();
    // 上游 `foldLoopBounds`：全是常量时取一个
    if ops.is_empty() && m.results.len() > 1 {
        let cs: Option<Vec<i64>> = m.results.iter().map(|r| if let AffineExpr::Const(c) = r { Some(*c) } else { None }).collect();
        if let Some(cs) = cs {
            let pick = if lower { cs.iter().max() } else { cs.iter().min() };
            if let Some(&c) = pick {
                m = AffineMap::constant(c);
            }
        }
    }
    if m == old && ops == operands {
        return None;
    }
    Some((m.attr(ctx), ops))
}

/// 上游 `AffineForOp::fold` 的界规范化
struct SimplifyAffineFor;

impl<'a> Rule<'a> for SimplifyAffineFor {
    type Root = affine::ForOp;

    fn rewrite(&self, f: &affine::ForOp, op: OpId, rw: &mut RuleRewriter<'_, 'a>) -> bool {
        let lb = simplify_bound(rw, f.lower_bound_map, &f.lower_bound_operands, true);
        let ub = simplify_bound(rw, f.upper_bound_map, &f.upper_bound_operands, false);
        if lb.is_none() && ub.is_none() {
            return false;
        }
        let mut n = f.clone();
        if let Some((m, o)) = lb {
            n.lower_bound_map = m;
            n.lower_bound_operands = o;
        }
        if let Some((m, o)) = ub {
            n.upper_bound_map = m;
            n.upper_bound_operands = o;
        }
        rw.update(op, &n)
    }
}
