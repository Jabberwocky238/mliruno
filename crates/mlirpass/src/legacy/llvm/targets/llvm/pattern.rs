use alloc::vec;
use alloc::vec::Vec;

use mlirformat::llvm_types::LlvmType;
use mlirformat::{Attribute, Type};

use super::{LlvmAttrs, LlvmTarget};
use crate::{ConversionRewriter, OpId, TypeConverter, ValueId};
use crate::prelude::*;
use mlirformat::llvm;

/// What the lowerings into llvm share: unrolling vectors, one-to-one rewrites, aggregates.
pub trait LlvmPatterns<'a> {
    fn pack_results(tc: &TypeConverter<'_>, types: &[Type<'a>]) -> Option<Type<'a>>;
    /// `to` of `operands`, of type `ty`: its result
    fn llvm_op(&mut self, to: LlvmTarget<'a>, operands: &[ValueId], ty: Type<'a>, attrs: &LlvmAttrs<'a>) -> ValueId;
    fn one_to_one_rewrite(&mut self, op: OpId, to: LlvmTarget<'a>, operands: &[ValueId], attrs: &LlvmAttrs<'a>) -> bool;
    fn unroll_vectors(&mut self, op: OpId, operands: &[ValueId], make: impl FnMut(&mut Self, Type<'a>, &[ValueId]) -> ValueId) -> bool;
    fn vector_one_to_one(&mut self, op: OpId, to: LlvmTarget<'a>, operands: &[ValueId], attrs: &LlvmAttrs<'a>) -> bool;
    fn value_bits(t: &Type<'_>) -> u32;
    fn i32_const(&mut self, v: i64) -> ValueId;
    fn sized_leaf(t: &Type<'_>) -> bool;
    fn aggregate_fields<'t>(t: &Type<'t>) -> Option<Vec<Type<'t>>>;
    fn fixed_size_aggregate(t: &Type<'_>, dst: &Type<'_>) -> bool;
    fn decompose(&mut self, src: ValueId, dst: Type<'a>, variable: bool) -> Option<Vec<ValueId>>;
    fn decompose_into(&mut self, src: ValueId, dst: &Type<'a>, out: &mut Vec<ValueId>);
    fn compose(&mut self, src: &[ValueId], dst: Type<'a>) -> ValueId;
    fn compose_from(&mut self, src: &[ValueId], at: &mut usize, dst: &Type<'a>) -> ValueId;
}

impl<'a> LlvmPatterns<'a> for ConversionRewriter<'_, 'a, '_> {
    fn pack_results(tc: &TypeConverter<'_>, types: &[Type<'a>]) -> Option<Type<'a>> {
        match types {
            [t] => tc.convert(t),
            ts => {
                let conv = ts.iter().map(|t| tc.convert(t).filter(LlvmType::compatible)).collect::<Option<Vec<_>>>()?;
                Some(LlvmType::literal(conv))
            }
        }
    }

    fn llvm_op(&mut self, to: LlvmTarget<'a>, operands: &[ValueId], ty: Type<'a>, attrs: &LlvmAttrs<'a>) -> ValueId {
        let op = to.make(&self.rw.body, operands, ty, attrs);
        self.emit_box(op)
    }

    fn one_to_one_rewrite(&mut self, op: OpId, to: LlvmTarget<'a>, operands: &[ValueId], attrs: &LlvmAttrs<'a>) -> bool {
        let Some(tc) = self.type_converter() else { return false };
        let types = self.rw.body.types(&self.rw.body[op].results.clone());
        if types.is_empty() {
            return false;
        }
        let Some(packed) = Self::pack_results(tc, &types) else { return false };
        let new = to.make(&self.rw.body, operands, packed, attrs);
        let n = self.emit_box(new);
        if types.len() == 1 {
            self.replace_values(op, &[n]);
            return true;
        }
        let results: Vec<ValueId> = (0..types.len()).map(|i| self.extract(n, &[i as i64])).collect();
        self.replace_values(op, &results);
        true
    }

    fn unroll_vectors(&mut self, op: OpId, operands: &[ValueId], mut make: impl FnMut(&mut Self, Type<'a>, &[ValueId]) -> ValueId) -> bool {
        let Some(tc) = self.type_converter() else { return false };
        let res_ty = self.rw.body[self.rw.body[op].results[0]].ty.clone();
        let Some(nd) = tc.convert(&res_ty).filter(LlvmType::compatible) else { return false };
        let mut sizes = Vec::new();
        let mut t = nd.clone();
        while let Ok(LlvmType::Array(n, e)) = LlvmType::try_from(&t) {
            sizes.push(n as i64);
            t = *e;
        }
        let one_d = t;
        let mut desc = self.poison(nd);
        let total: i64 = sizes.iter().product();
        for linear in 0..total {
            let mut pos = vec![0i64; sizes.len()];
            let mut rest = linear;
            for (i, s) in sizes.iter().enumerate().rev() {
                pos[i] = rest % s;
                rest /= s;
            }
            let pieces: Vec<ValueId> = operands.iter().map(|v| self.extract(*v, &pos)).collect();
            let v = make(self, one_d.clone(), &pieces);
            desc = self.insert_value(desc, v, &pos);
        }
        self.replace_values(op, &[desc]);
        true
    }

    fn vector_one_to_one(&mut self, op: OpId, to: LlvmTarget<'a>, operands: &[ValueId], attrs: &LlvmAttrs<'a>) -> bool {
        if operands.is_empty() || !operands.iter().all(|v| LlvmType::compatible(&self.rw.body[*v].ty)) {
            return false;
        }
        if !matches!(LlvmType::try_from(&self.rw.body[operands[0]].ty), Ok(LlvmType::Array(..))) {
            return self.one_to_one_rewrite(op, to, operands, attrs);
        }
        self.unroll_vectors(op, operands, |cr, ty, pieces| {
            let new = to.make(&cr.rw.body, pieces, ty, attrs);
            cr.emit_box(new)
        })
    }

    fn value_bits(t: &Type<'_>) -> u32 {
        match t {
            Type::Shaped(s) => s.dims().unwrap_or_default().iter().product::<i64>() as u32 * s.elem.bit_width().unwrap_or(0),
            t => t.bit_width().unwrap_or(0),
        }
    }

    fn i32_const(&mut self, v: i64) -> ValueId {
        self.llvm_constant(Attribute::i32(v), Type::int(32))
    }

    fn sized_leaf(t: &Type<'_>) -> bool {
        matches!(t, Type::Integer { .. } | Type::Float(_)) || matches!(t, Type::Shaped(s) if s.kind == mlirformat::ShapedKind::Vector)
    }

    fn aggregate_fields<'t>(t: &Type<'t>) -> Option<Vec<Type<'t>>> {
        match LlvmType::try_from(t).ok()? {
            LlvmType::Array(n, e) => Some(vec![(*e).clone(); n as usize]),
            LlvmType::Struct { body: Some(body), .. } => Some(body),
            _ => None,
        }
    }

    fn fixed_size_aggregate(t: &Type<'_>, dst: &Type<'_>) -> bool {
        if t == dst {
            return true;
        }
        match Self::aggregate_fields(t) {
            Some(fields) => fields.iter().all(|f| Self::fixed_size_aggregate(f, dst)),
            None => Self::sized_leaf(t),
        }
    }

    fn decompose(&mut self, src: ValueId, dst: Type<'a>, variable: bool) -> Option<Vec<ValueId>> {
        if !variable && !Self::fixed_size_aggregate(&self.rw.body[src].ty.clone(), &dst) {
            return None;
        }
        let mut out = Vec::new();
        self.decompose_into(src, &dst, &mut out);
        Some(out)
    }

    fn decompose_into(&mut self, src: ValueId, dst: &Type<'a>, out: &mut Vec<ValueId>) {
        let st = self.rw.body[src].ty.clone();
        if st == *dst {
            out.push(src);
            return;
        }
        if let Some(fields) = Self::aggregate_fields(&st) {
            for (i, f) in fields.into_iter().enumerate() {
                let e = self.emit(llvm::ExtractValueOp { container: src, position: Attribute::dense_i64(&[i as i64]), container_ty: self.ty(src), res: f, ..Default::default() });
                self.decompose_into(e, dst, out);
            }
            return;
        }
        if !Self::sized_leaf(&st) {
            out.push(src);
            return;
        }
        let (sb, db) = (Self::value_bits(&st), Self::value_bits(dst));
        if sb == db {
            out.push(self.emit(llvm::BitcastOp { arg: src, arg_ty: self.ty(src), res: dst.clone(), ..Default::default() }));
            return;
        }
        if db > sb {
            let mut v = src;
            if st != Type::int(sb) {
                v = self.emit(llvm::BitcastOp { arg: v, arg_ty: self.ty(v), res: Type::int(sb), ..Default::default() });
            }
            out.push(self.emit(llvm::ZExtOp { arg: v, arg_ty: self.ty(v), res: Type::int(db), ..Default::default() }));
            return;
        }
        let n = i64::from(sb.div_ceil(db));
        let rounded = n as u32 * db;
        let mut v = src;
        if rounded != sb {
            if st != Type::int(sb) {
                v = self.emit(llvm::BitcastOp { arg: v, arg_ty: self.ty(v), res: Type::int(sb), ..Default::default() });
            }
            v = self.emit(llvm::ZExtOp { arg: v, arg_ty: self.ty(v), res: Type::int(rounded), ..Default::default() });
        }
        let vt = Type::vector(&[n], &[], dst.clone());
        let v = self.emit(llvm::BitcastOp { arg: v, arg_ty: self.ty(v), res: vt, ..Default::default() });
        for i in 0..n {
            let idx = self.i32_const(i);
            out.push(self.emit(llvm::ExtractElementOp { vector: v, position: idx, vector_ty: self.ty(v), position_ty: self.ty(idx), res: dst.clone(), ..Default::default() }));
        }
    }

    fn compose(&mut self, src: &[ValueId], dst: Type<'a>) -> ValueId {
        let mut at = 0;
        self.compose_from(src, &mut at, &dst)
    }

    fn compose_from(&mut self, src: &[ValueId], at: &mut usize, dst: &Type<'a>) -> ValueId {
        if let Some(fields) = Self::aggregate_fields(dst) {
            let mut r = self.poison(dst.clone());
            for (i, f) in fields.iter().enumerate() {
                let v = self.compose_from(src, at, f);
                r = self.emit(llvm::InsertValueOp { container: r, value: v, position: Attribute::dense_i64(&[i as i64]), value_ty: self.ty(v), res: dst.clone(), ..Default::default() });
            }
            return r;
        }
        if !Self::sized_leaf(dst) {
            *at += 1;
            return src[*at - 1];
        }
        let db = Self::value_bits(dst);
        let front = src[*at];
        let ft = self.rw.body[front].ty.clone();
        if ft == *dst {
            *at += 1;
            return front;
        }
        if Self::sized_leaf(&ft) && Self::value_bits(&ft) >= db {
            *at += 1;
            let sb = Self::value_bits(&ft);
            let mut r = front;
            if db < sb {
                if ft != Type::int(sb) {
                    r = self.emit(llvm::BitcastOp { arg: r, arg_ty: self.ty(r), res: Type::int(sb), ..Default::default() });
                }
                r = self.emit(llvm::TruncOp { arg: r, arg_ty: self.ty(r), res: Type::int(db), ..Default::default() });
            }
            if self.rw.body[r].ty != *dst {
                r = self.emit(llvm::BitcastOp { arg: r, arg_ty: self.ty(r), res: dst.clone(), ..Default::default() });
            }
            return r;
        }
        let eb = Self::value_bits(&ft);
        let n = i64::from(db.div_ceil(eb));
        let rounded = n as u32 * eb;
        let vt = Type::vector(&[n], &[], ft);
        let mut r = self.poison(vt.clone());
        for i in 0..n {
            let idx = self.i32_const(i);
            r = { let v1 = src[*at]; self.emit(llvm::InsertElementOp { vector: r, value: v1, position: idx, value_ty: self.ty(v1), position_ty: self.ty(idx), res: vt.clone(), ..Default::default() }) };
            *at += 1;
        }
        if rounded != db {
            r = self.emit(llvm::BitcastOp { arg: r, arg_ty: self.ty(r), res: Type::int(rounded), ..Default::default() });
            r = self.emit(llvm::TruncOp { arg: r, arg_ty: self.ty(r), res: Type::int(db), ..Default::default() });
            if Type::int(db) != *dst {
                r = self.emit(llvm::BitcastOp { arg: r, arg_ty: self.ty(r), res: dst.clone(), ..Default::default() });
            }
        } else if vt != *dst {
            r = self.emit(llvm::BitcastOp { arg: r, arg_ty: self.ty(r), res: dst.clone(), ..Default::default() });
        }
        r
    }
}

/// What a `#[map(From => llvm::Op, via = map_to_llvm(..))]` does on its way: the checks and
/// attribute rewrites a one-to-one lowering into llvm needs.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct MapFlags(u8);

impl MapFlags {
    pub const NONE: MapFlags = MapFlags(0);
    /// `fastmath` becomes llvm's `fastmathFlags`
    pub const FASTMATH: MapFlags = MapFlags(1);
    /// `overflowFlags` becomes llvm's
    pub const OVERFLOW: MapFlags = MapFlags(2);
    /// Declines when an operand or result is a float llvm doesn't take
    pub const FP: MapFlags = MapFlags(4);
    /// Scalars only: no unrolling of vector operands
    pub const SCALAR: MapFlags = MapFlags(8);
    /// Declines when the op carries a `roundingmode`
    pub const UNCONSTRAINED: MapFlags = MapFlags(16);

    fn has(self, f: MapFlags) -> bool {
        self.0 & f.0 != 0
    }
}

impl core::ops::BitOr for MapFlags {
    type Output = MapFlags;

    fn bitor(self, r: MapFlags) -> MapFlags {
        MapFlags(self.0 | r.0)
    }
}

/// `op` as the llvm op `to`, one to one (unrolled over vectors unless [`MapFlags::SCALAR`])
pub fn map_to_llvm<'a>(cr: &mut ConversionRewriter<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], to: LlvmTarget<'a>, flags: MapFlags) -> bool {
    if flags.has(MapFlags::UNCONSTRAINED) && cr.rw.body[op].get("roundingmode").is_some() {
        return false;
    }
    if flags.has(MapFlags::FP) && cr.unsupported_fp_op(op) {
        return false;
    }
    let Some(ops) = ConversionRewriter::one_to_one(operands) else { return false };
    let o = &cr.rw.body[op];
    let attrs = LlvmAttrs {
        fastmath: flags.has(MapFlags::FASTMATH).then(|| super::llvm_fastmath(o.get("fastmath").as_ref())),
        overflow: flags.has(MapFlags::OVERFLOW).then(|| super::llvm_overflow(o.get("overflowFlags").as_ref())),
        exact: o.has_flag("isExact"),
        value: o.get("value"),
        ..LlvmAttrs::default()
    };
    if flags.has(MapFlags::SCALAR) { cr.one_to_one_rewrite(op, to, &ops, &attrs) } else { cr.vector_one_to_one(op, to, &ops, &attrs) }
}
