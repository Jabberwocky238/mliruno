//! 向量下标逐元素展开：`ub.poison` 起头，逐个位置 `vector.extract` / `vector.insert`
//! （上游 `AffineExpandIndexOpsAsAffine.cpp` 里用 `StaticTileOffsetRange` 的那部分）。

use alloc::vec::Vec;

use mlircontext::{Attribute, Dim, OpId, Ty, Type, ValueId};
use mlirformat::dialects::{ub, vector};

use crate::Rewriter;

pub(super) struct VectorUnroll<'r, 's, 'a> {
    rw: &'r mut Rewriter<'s, 'a>,
    before: OpId,
    /// `vector<..xindex>`
    ty: Type<'static>,
}

impl<'r, 's, 'a> VectorUnroll<'r, 's, 'a> {
    pub(super) fn new(rw: &'r mut Rewriter<'s, 'a>, before: OpId, ty: Type<'static>) -> Self {
        Self { rw, before, ty }
    }

    pub(super) fn rw(&mut self) -> &mut Rewriter<'s, 'a> {
        self.rw
    }

    /// 各元素位置，行优先（上游 `StaticTileOffsetRange(shape, 1..1)`）
    pub(super) fn positions(&self) -> Vec<Vec<i64>> {
        let shape: Vec<i64> = self.ty.shape().map(|d| d.iter().map(|x| if let Dim::Static(n) = x { *n } else { 0 }).collect()).unwrap_or_default();
        let mut out = Vec::new();
        let mut pos = alloc::vec![0i64; shape.len()];
        if shape.iter().any(|&n| n <= 0) {
            return out;
        }
        loop {
            out.push(pos.clone());
            let mut k = shape.len();
            loop {
                if k == 0 {
                    return out;
                }
                k -= 1;
                pos[k] += 1;
                if pos[k] < shape[k] {
                    break;
                }
                pos[k] = 0;
            }
        }
    }

    pub(super) fn poison(&mut self) -> ValueId {
        let h_result = self.rw.ssa().interners().legacy_ty(&self.ty);
        let o = self.rw.create(&ub::PoisonOp { result: h_result, ..Default::default() }, self.before);
        self.rw.ssa().op(o).result(0)
    }

    pub(super) fn extract(&mut self, source: ValueId, pos: &[i64]) -> ValueId {
        let o = self.rw.create(&vector::ExtractOp { source, static_position: Attribute::dense_i64(pos), result: Ty::INDEX, ..Default::default() }, self.before);
        self.rw.ssa().op(o).result(0)
    }

    pub(super) fn insert(&mut self, value: ValueId, dest: ValueId, pos: &[i64]) -> ValueId {
        let result_ty = self.rw.ssa().interners().legacy_ty(&self.ty);
        let o = self.rw.create(&vector::InsertOp { value_to_store: value, dest, static_position: Attribute::dense_i64(pos), result: result_ty, ..Default::default() }, self.before);
        self.rw.ssa().op(o).result(0)
    }
}
