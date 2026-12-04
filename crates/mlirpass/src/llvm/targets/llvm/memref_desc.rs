use alloc::vec::Vec;

use mlirformat::{Attribute, Dim, Shaped, Type};

use crate::{ConversionRewriter, Listener, LlvmOptions, MemrefLayout, Rewriter, ValueId};
use mlirformat::llvm;
use crate::prelude::*;

/// Reading memref descriptors' fields with a conversion rewriter.
pub trait MemrefDescAccess<'a> {
    fn index_const(&mut self, ty: &Type<'a>, v: i64) -> ValueId;
    fn pack_desc(&mut self, desc_ty: Type<'a>, rank: usize, fields: &[ValueId]) -> ValueId;
    fn unpack_desc(&mut self, desc: ValueId, rank: usize) -> Vec<ValueId>;
    fn desc_from_static(&mut self, opts: LlvmOptions, s: &Shaped<'a>, desc_ty: Type<'a>, ptr: ValueId, aligned: ValueId) -> Option<ValueId>;
}

impl<'a> MemrefDescAccess<'a> for ConversionRewriter<'_, 'a, '_> {
    fn index_const(&mut self, ty: &Type<'a>, v: i64) -> ValueId {
        self.rw.index_const(ty, v)
    }

    fn pack_desc(&mut self, desc_ty: Type<'a>, rank: usize, fields: &[ValueId]) -> ValueId {
        self.rw.pack_desc(desc_ty, rank, fields)
    }

    fn unpack_desc(&mut self, desc: ValueId, rank: usize) -> Vec<ValueId> {
        let mut out = Vec::new();
        for p in [0, 1, 2] {
            out.push(self.extract(desc, &[p]));
        }
        for i in 0..rank as i64 {
            out.push(self.extract(desc, &[3, i]));
        }
        for i in 0..rank as i64 {
            out.push(self.extract(desc, &[4, i]));
        }
        out
    }

    fn desc_from_static(&mut self, opts: LlvmOptions, s: &Shaped<'a>, desc_ty: Type<'a>, ptr: ValueId, aligned: ValueId) -> Option<ValueId> {
        self.rw.desc_from_static(opts, s, desc_ty, ptr, aligned)
    }
}

/// Building memref descriptors with a rewriter.
pub trait MemrefDescBuild<'a> {
    fn poison_desc(&mut self, desc_ty: Type<'a>) -> ValueId;
    fn insert_at(&mut self, agg: ValueId, v: ValueId, pos: &[i64]) -> ValueId;
    fn index_const(&mut self, ty: &Type<'a>, v: i64) -> ValueId;
    fn pack_desc(&mut self, desc_ty: Type<'a>, rank: usize, fields: &[ValueId]) -> ValueId;
    fn pack_unranked(&mut self, desc_ty: Type<'a>, fields: &[ValueId]) -> ValueId;
    fn desc_from_static(&mut self, opts: LlvmOptions, s: &Shaped<'a>, desc_ty: Type<'a>, ptr: ValueId, aligned: ValueId) -> Option<ValueId>;
}

impl<'r, 'a, L: Listener<'a> + ?Sized> MemrefDescBuild<'a> for Rewriter<'r, 'a, L> {
    fn poison_desc(&mut self, desc_ty: Type<'a>) -> ValueId {
        let o = self.emit(llvm::PoisonOp { res: desc_ty, ..Default::default() });
        self.body[o].results[0]
    }

    fn insert_at(&mut self, agg: ValueId, v: ValueId, pos: &[i64]) -> ValueId {
        let ty = self.body[agg].ty.clone();
        let value_ty = self.body[v].ty.clone();
        let o = self.emit(llvm::InsertValueOp { container: agg, value: v, position: Attribute::dense_i64(pos), value_ty, res: ty, ..Default::default() });
        self.body[o].results[0]
    }

    fn index_const(&mut self, ty: &Type<'a>, v: i64) -> ValueId {
        let o = self.emit(llvm::ConstantOp { value: Attribute::index(v), res: ty.clone(), ..Default::default() });
        self.body[o].results[0]
    }

    fn pack_desc(&mut self, desc_ty: Type<'a>, rank: usize, fields: &[ValueId]) -> ValueId {
        let mut d = self.poison_desc(desc_ty);
        for p in [0, 1, 2] {
            d = self.insert_at(d, fields[p], &[p as i64]);
        }
        for i in 0..rank {
            d = self.insert_at(d, fields[3 + i], &[3, i as i64]);
            d = self.insert_at(d, fields[3 + rank + i], &[4, i as i64]);
        }
        d
    }

    fn pack_unranked(&mut self, desc_ty: Type<'a>, fields: &[ValueId]) -> ValueId {
        let mut d = self.poison_desc(desc_ty);
        d = self.insert_at(d, fields[0], &[0]);
        self.insert_at(d, fields[1], &[1])
    }

    fn desc_from_static(&mut self, opts: LlvmOptions, s: &Shaped<'a>, desc_ty: Type<'a>, ptr: ValueId, aligned: ValueId) -> Option<ValueId> {
        let (strides, offset) = s.strides_and_offset()?;
        let idx = opts.index();
        let mut d = self.poison_desc(desc_ty);
        d = self.insert_at(d, ptr, &[0]);
        d = self.insert_at(d, aligned, &[1]);
        let o = self.index_const(&idx, offset);
        d = self.insert_at(d, o, &[2]);
        for (i, dim) in s.shape.as_ref()?.iter().enumerate() {
            let Dim::Static(n) = dim else { return None };
            let size = self.index_const(&idx, *n);
            d = self.insert_at(d, size, &[3, i as i64]);
            let st = self.index_const(&idx, strides[i]);
            d = self.insert_at(d, st, &[4, i as i64]);
        }
        Some(d)
    }
}
