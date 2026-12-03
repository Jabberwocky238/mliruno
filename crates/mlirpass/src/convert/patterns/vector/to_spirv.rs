use alloc::vec;
use alloc::vec::Vec;
use mlirformat::{vector, vector_hand};

use crate::patterns;
use mlirformat::spirv_types::SpirvType;
use mlirformat::{ApFloat, Attribute, Const, Scalar, Type};

use crate::{SpirvTypes, TargetEnv};
use crate::{ConversionRewriter, OpData, OpId, ValueId};
use crate::prelude::*;
use mlirformat::spirv;
use mlirformat::arith;

type Cr<'r, 'a, 'p> = ConversionRewriter<'r, 'a, 'p>;

#[derive(Debug, Clone, Copy)]
pub struct VectorSpirvOptions {
    pub index64: bool,
    pub kernel: bool,
}

pub struct VectorToSpirv;

const POISON: i64 = -1;

impl VectorToSpirv {
    fn i32_array<'a>(xs: &[i64]) -> Attribute<'a> {
        Attribute::int_array_of(32, xs)
    }

    fn ints(a: Option<&Attribute<'_>>) -> Vec<i64> {
        match a {
            Some(Attribute::Array(es)) => es
                .iter()
                .filter_map(|e| match e {
                    Attribute::Int { lit, .. } => lit.parse().ok(),
                    e => Const::try_from(e).ok()?.as_int().map(|i| i.signed() as i64),
                })
                .collect(),
            Some(Attribute::DenseArray { values, .. }) => values.iter().filter_map(|v| v.parse().ok()).collect(),
            _ => Vec::new(),
        }
    }

    fn scalar(t: &Type<'_>) -> bool {
        TargetEnv::is_scalar(t)
    }

    fn result_ty<'a>(cr: &Cr<'_, 'a, '_>, op: OpId, i: usize) -> Option<Type<'a>> {
        let r = cr.rw.body[op].results[i];
        cr.converted(&cr.rw.body[r].ty)
    }

    fn extract<'a>(cr: &mut Cr<'_, 'a, '_>, v: ValueId, i: i64, ty: Type<'a>) -> ValueId {
        cr.emit(spirv::CompositeExtractOp::new(v, Self::i32_array(&[i]), cr.ty(v), ty))
    }

    fn sanitize<'a>(cr: &mut Cr<'_, 'a, '_>, index: ValueId, size: i64) -> ValueId {
        let ty = cr.rw.body[index].ty.clone();
        if (size as u64).is_power_of_two() {
            let m = cr.spirv_const(ty.clone(), Attribute::integer(i128::from(size - 1), ty.clone()));
            return cr.emit(spirv::BitwiseAndOp::new(index, m, ty));
        }
        let p = cr.spirv_const(ty.clone(), Attribute::integer(i128::from(POISON), ty.clone()));
        let c = cr.emit(spirv::IEqualOp::new(index, p, cr.ty(index), Type::I1));
        let zero = cr.spirv_int_like(&ty, 0);
        cr.emit(spirv::SelectOp::new(c, zero, index, cr.ty(c), ty))
    }

    fn element_count(cr: &Cr<'_, '_, '_>, v: ValueId) -> i64 {
        cr.rw.body[v].ty.element_count().unwrap_or(1) as i64
    }

    fn combine<'a>(cr: &mut Cr<'_, 'a, '_>, kind: &str, ty: &Type<'a>, l: ValueId, r: ValueId, gl: bool) -> Option<ValueId> {
        let float = matches!(ty, Type::Float(_));
        let name = match (kind, float, gl) {
            ("add", false, _) => "spirv.IAdd",
            ("add", true, _) => "spirv.FAdd",
            ("mul", false, _) => "spirv.IMul",
            ("mul", true, _) => "spirv.FMul",
            ("minui", _, true) => "spirv.GL.UMin",
            ("minsi", _, true) => "spirv.GL.SMin",
            ("maxui", _, true) => "spirv.GL.UMax",
            ("maxsi", _, true) => "spirv.GL.SMax",
            ("minui", _, false) => "spirv.CL.u_min",
            ("minsi", _, false) => "spirv.CL.s_min",
            ("maxui", _, false) => "spirv.CL.u_max",
            ("maxsi", _, false) => "spirv.CL.s_max",
            ("and", false, _) => "spirv.BitwiseAnd",
            ("or", false, _) => "spirv.BitwiseOr",
            ("xor", false, _) => "spirv.BitwiseXor",
            _ => return None,
        };
        Some(cr.build(OpData::build(name).operands(&[l, r]), ty.clone()))
    }

    fn reduce<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, ops: &[ValueId], f: &dyn Fn(&mut Cr<'_, 'a, '_>, &str, &Type<'a>, ValueId, ValueId) -> Option<ValueId>) -> bool {
        let Some(ty) = Self::result_ty(cr, op, 0) else { return false };
        let src = cr.rw.body[cr.rw.body[op].operands()[0]].ty.clone();
        if src.shape().is_none_or(|s| s.len() != 1) {
            return false;
        }
        let Some(Attribute::Extended { ext, .. }) = cr.rw.body[op].get("kind") else { return false };
        let kind = alloc::string::String::from(ext.body.as_deref().unwrap_or("").trim_matches(['<', '>']));
        let n = src.element_count().unwrap_or(0) as i64;
        let elem = src.element_type().clone();
        let mut values: Vec<ValueId> = (0..n).map(|i| Self::extract(cr, ops[0], i, elem.clone())).collect();
        if ty == Type::I1 && matches!(&*kind, "or" | "and") {
            let (all, combine) = if kind == "or" { ("spirv.Any", "spirv.LogicalOr") } else { ("spirv.All", "spirv.LogicalAnd") };
            let mut r = cr.build(OpData::build(all).operands(&[ops[0]]), ty.clone());
            if let Some(&acc) = ops.get(1) {
                r = cr.build(OpData::build(combine).operands(&[r, acc]), ty);
            }
            cr.replace_values(op, &[r]);
            return true;
        }
        values.extend(ops.get(1).copied());
        let mut acc = values[0];
        for next in &values[1..] {
            let Some(v) = f(cr, &kind, &ty, acc, *next) else { return false };
            acc = v;
        }
        cr.replace_values(op, &[acc]);
        true
    }

    fn vector_ptr<'a>(cr: &mut Cr<'_, 'a, '_>, mt: &Type<'a>, base: ValueId, indices: &[ValueId], vt: &Type<'a>, o: VectorSpirvOptions) -> Option<ValueId> {
        let Type::Shaped(s) = mt else { return None };
        let storage = SpirvTypes::storage_class(s)?;
        let mo = crate::MemrefSpirvOptions { index64: o.index64, kernel: o.kernel, bool_bits: 8 };
        let ptr = crate::MemrefToSpirv::element_ptr(cr, s, base, indices, mo)?;
        if vt.element_count() == Some(1) {
            return Some(ptr);
        }
        Some(cr.emit(spirv::BitcastOp::new(ptr, cr.ty(ptr), SpirvType::ptr(vt.clone(), &storage))))
    }

    fn alignment<'a>(cr: &Cr<'_, 'a, '_>, op: OpId) -> Option<Vec<(&'static str, Attribute<'a>)>> {
        let a = Const::try_from(&cr.rw.body[op].get("alignment")?).ok()?.as_int()?.bits();
        Some(vec![("memory_access", Cr::spirv_enum("memory_access", "Aligned")), ("alignment", Attribute::i32(a as i64))])
    }
}

#[patterns(converter, options = VectorSpirvOptions)]
impl VectorToSpirv {
    #[convert(vector::BitCastOp)]
    fn bitcast<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: VectorSpirvOptions, _: vector::BitCastOp<'a>) -> bool {
        let Some(ops) = Cr::one_to_one(operands) else { return false };
        let Some(dst) = Self::result_ty(cr, op, 0) else { return false };
        let src = cr.rw.body[ops[0]].ty.clone();
        if dst == src {
            cr.replace_values(op, &[ops[0]]);
            return true;
        }
        let bits = |t: &Type<'_>| t.element_count().unwrap_or(1) as u32 * t.element_type().bit_width().unwrap_or(0);
        if bits(&dst) != bits(&src) {
            return false;
        }
        let v = cr.emit(spirv::BitcastOp::new(ops[0], cr.ty(ops[0]), dst));
        cr.replace_values(op, &[v]);
        true
    }

    #[convert(vector::BroadcastOp)]
    fn broadcast<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: VectorSpirvOptions, _: vector::BroadcastOp<'a>) -> bool {
        let Some(ops) = Cr::one_to_one(operands) else { return false };
        let Some(ty) = Self::result_ty(cr, op, 0) else { return false };
        if Self::scalar(&ty) {
            cr.replace_values(op, &[ops[0]]);
            return true;
        }
        let r = cr.rw.body[op].results[0];
        let n = cr.rw.body[r].ty.element_count().unwrap_or(1);
        let v = cr.gen1::<spirv::CompositeConstructOp>(&vec![ops[0]; n as usize], ty);
        cr.replace_values(op, &[v]);
        true
    }

    #[convert(vector::ExtractOp)]
    fn extract_op<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: VectorSpirvOptions, _: vector::ExtractOp<'a>) -> bool {
        let Some(ops) = Cr::one_to_one(operands) else { return false };
        let Some(ty) = Self::result_ty(cr, op, 0) else { return false };
        if Self::scalar(&cr.rw.body[ops[0]].ty) {
            cr.replace_values(op, &[ops[0]]);
            return true;
        }
        let pos = Self::ints(cr.rw.body[op].get("static_position").as_ref());
        let v = match pos.first() {
            Some(&p) if p != i64::MIN => {
                if p == POISON {
                    return false;
                }
                Self::extract(cr, ops[0], p, ty)
            }
            _ => {
                let n = Self::element_count(cr, cr.rw.body[op].operands()[0]);
                let i = Self::sanitize(cr, ops[1], n);
                cr.emit(spirv::VectorExtractDynamicOp::new(ops[0], i, cr.ty(ops[0]), cr.ty(i), ty))
            }
        };
        cr.replace_values(op, &[v]);
        true
    }

    #[convert(vector::ExtractStridedSliceOp)]
    fn extract_strided_slice<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: VectorSpirvOptions, _: vector::ExtractStridedSliceOp<'a>) -> bool {
        let Some(ops) = Cr::one_to_one(operands) else { return false };
        let Some(ty) = Self::result_ty(cr, op, 0) else { return false };
        let d = &cr.rw.body[op];
        let (offset, size, stride) = (Self::ints(d.get("offsets").as_ref())[0], Self::ints(d.get("sizes").as_ref())[0], Self::ints(d.get("strides").as_ref())[0]);
        if stride != 1 {
            return false;
        }
        let v = if Self::scalar(&ty) {
            Self::extract(cr, ops[0], offset, ty)
        } else {
            let idx: Vec<i64> = (offset..offset + size).collect();
            cr.emit(spirv::VectorShuffleOp::new(ops[0], ops[0], Self::i32_array(&idx), cr.ty(ops[0]), cr.ty(ops[0]), ty))
        };
        cr.replace_values(op, &[v]);
        true
    }

    #[convert(vector::FMAOp)]
    fn fma_gl<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: VectorSpirvOptions, _: vector::FMAOp<'a>) -> bool {
        let Some(ops) = Cr::one_to_one(operands) else { return false };
        let Some(ty) = Self::result_ty(cr, op, 0) else { return false };
        let v = cr.emit(spirv::GLFmaOp::new(ops[0], ops[1], ops[2], cr.ty(ops[0]), cr.ty(ops[1]), cr.ty(ops[2]), ty));
        cr.replace_values(op, &[v]);
        true
    }

    #[convert(vector::FMAOp)]
    fn fma_cl<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: VectorSpirvOptions, _: vector::FMAOp<'a>) -> bool {
        let Some(ops) = Cr::one_to_one(operands) else { return false };
        let Some(ty) = Self::result_ty(cr, op, 0) else { return false };
        let v = cr.emit(spirv::CLFmaOp::new(ops[0], ops[1], ops[2], ty));
        cr.replace_values(op, &[v]);
        true
    }

    #[convert(vector::FromElementsOp)]
    fn from_elements<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: VectorSpirvOptions, _: vector::FromElementsOp<'a>) -> bool {
        let Some(ops) = Cr::one_to_one(operands) else { return false };
        let Some(ty) = Self::result_ty(cr, op, 0) else { return false };
        let v = if Self::scalar(&ty) { ops[0] } else { cr.gen1::<spirv::CompositeConstructOp>(&ops, ty) };
        cr.replace_values(op, &[v]);
        true
    }

    #[convert(vector::ToElementsOp)]
    fn to_elements<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: VectorSpirvOptions, _: vector::ToElementsOp<'a>) -> bool {
        let Some(ops) = Cr::one_to_one(operands) else { return false };
        let results = cr.rw.body[op].results.clone();
        if Self::scalar(&cr.rw.body[ops[0]].ty) {
            cr.replace_values(op, &[ops[0]]);
            return true;
        }
        let Some(ty) = cr.converted(&cr.rw.body[results[0]].ty.clone()) else { return false };
        let mut out = Vec::new();
        for (i, r) in results.iter().enumerate() {
            if cr.rw.body[*r].uses.is_empty() {
                out.push(Vec::new());
                continue;
            }
            out.push(vec![Self::extract(cr, ops[0], i as i64, ty.clone())]);
        }
        cr.replace(op, out);
        true
    }

    #[convert(vector::InsertOp)]
    fn insert<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: VectorSpirvOptions, _: vector::InsertOp<'a>) -> bool {
        let Some(ops) = Cr::one_to_one(operands) else { return false };
        let orig = cr.rw.body[op].operands();
        if matches!(cr.rw.body[orig[0]].ty, Type::Shaped(_)) {
            return false;
        }
        let dest_t = cr.rw.body[orig[1]].ty.clone();
        if cr.converted(&dest_t).is_none() {
            return false;
        }
        if dest_t.element_count() == Some(1) {
            cr.replace_values(op, &[ops[0]]);
            return true;
        }
        let ty = cr.rw.body[ops[1]].ty.clone();
        let pos = Self::ints(cr.rw.body[op].get("static_position").as_ref());
        let v = match pos.first() {
            Some(&p) if p != i64::MIN => {
                if p == POISON {
                    return false;
                }
                cr.emit(spirv::CompositeInsertOp::new(ops[0], ops[1], Self::i32_array(&[p]), cr.ty(ops[0]), cr.ty(ops[1]), ty))
            }
            _ => {
                let n = dest_t.element_count().unwrap_or(1) as i64;
                let i = Self::sanitize(cr, ops[2], n);
                cr.emit(spirv::VectorInsertDynamicOp::new(orig[1], ops[0], i, cr.ty(ops[0]), cr.ty(i), dest_t.clone()))
            }
        };
        cr.replace_values(op, &[v]);
        true
    }

    #[convert(vector::InsertStridedSliceOp)]
    fn insert_strided_slice<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: VectorSpirvOptions, _: vector::InsertStridedSliceOp<'a>) -> bool {
        let Some(ops) = Cr::one_to_one(operands) else { return false };
        let (src, dst) = (ops[0], ops[ops.len() - 1]);
        let d = &cr.rw.body[op];
        let (offset, stride) = (Self::ints(d.get("offsets").as_ref())[0], Self::ints(d.get("strides").as_ref())[0]);
        if stride != 1 {
            return false;
        }
        let dty = cr.rw.body[dst].ty.clone();
        let v = if Self::scalar(&cr.rw.body[src].ty) {
            cr.emit(spirv::CompositeInsertOp::new(src, dst, Self::i32_array(&[offset]), cr.ty(src), cr.ty(dst), dty))
        } else {
            let total = dty.element_count().unwrap_or(0) as i64;
            let size = Self::element_count(cr, src);
            let mut idx: Vec<i64> = (0..total).collect();
            for (k, i) in idx[offset as usize..(offset + size) as usize].iter_mut().enumerate() {
                *i = total + k as i64;
            }
            cr.emit(spirv::VectorShuffleOp::new(dst, src, Self::i32_array(&idx), cr.ty(dst), cr.ty(src), dty))
        };
        cr.replace_values(op, &[v]);
        true
    }

    #[convert(vector::ReductionOp)]
    fn reduction_gl<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: VectorSpirvOptions, _: vector::ReductionOp<'a>) -> bool {
        let Some(ops) = Cr::one_to_one(operands) else { return false };
        Self::reduce(cr, op, &ops, &|cr, k, t, l, r| Self::combine(cr, k, t, l, r, true))
    }

    #[convert(vector::ReductionOp)]
    fn reduction_cl<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: VectorSpirvOptions, _: vector::ReductionOp<'a>) -> bool {
        let Some(ops) = Cr::one_to_one(operands) else { return false };
        Self::reduce(cr, op, &ops, &|cr, k, t, l, r| Self::combine(cr, k, t, l, r, false))
    }

    #[convert(vector::ReductionOp)]
    fn reduction_float_cl<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: VectorSpirvOptions, _: vector::ReductionOp<'a>) -> bool {
        let Some(ops) = Cr::one_to_one(operands) else { return false };
        Self::reduce(cr, op, &ops, &|cr, k, t, l, r| {
            let n = match k {
                "maximumf" | "maxnumf" => "spirv.CL.fmax",
                "minimumf" | "minnumf" => "spirv.CL.fmin",
                _ => return None,
            };
            Some(cr.build(OpData::build(n).operands(&[l, r]), t.clone()))
        })
    }

    #[convert(vector::ReductionOp)]
    fn reduction_float_gl<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: VectorSpirvOptions, _: vector::ReductionOp<'a>) -> bool {
        let Some(ops) = Cr::one_to_one(operands) else { return false };
        Self::reduce(cr, op, &ops, &|cr, k, t, l, r| {
            let n = match k {
                "maximumf" | "maxnumf" => "spirv.GL.FMax",
                "minimumf" | "minnumf" => "spirv.GL.FMin",
                _ => return None,
            };
            Some(cr.build(OpData::build(n).operands(&[l, r]), t.clone()))
        })
    }

    #[convert(vector::ReductionOp, benefit = 2)]
    fn reduction_dot<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: VectorSpirvOptions, _: vector::ReductionOp<'a>) -> bool {
        let Some(ops) = Cr::one_to_one(operands) else { return false };
        if !matches!(cr.rw.body[op].get("kind"), Some(Attribute::Extended { ext, .. }) if ext.body.as_deref().unwrap_or("").trim_matches(['<', '>']) == "add") {
            return false;
        }
        let Some(ty @ Type::Float(_)) = Self::result_ty(cr, op, 0) else { return false };
        let (vec, acc) = (ops[0], ops.get(1).copied());
        let vt = cr.rw.body[vec].ty.clone();
        let Type::Shaped(vs) = &vt else {
            match acc {
                Some(acc) => {
                    cr.replace_by(op, spirv::FAddOp::new(acc, vec, ty));
                }
                None => cr.replace_values(op, &[vec]),
            }
            return true;
        };
        let (lhs, rhs) = match cr.rw.body.def_op(vec).filter(|d| cr.rw.body[*d].is::<arith::MulF>()) {
            Some(mul) => (cr.rw.body[mul].operands()[0], cr.rw.body[mul].operands()[1]),
            None => {
                let Type::Float(k) = *vs.elem else { return false };
                let one = Const::splat(Scalar::Float(ApFloat::from_f64(k, 1.0).expect("a float")), vt.clone());
                (vec, cr.spirv_const(vt.clone(), one.into()))
            }
        };
        let mut res = cr.emit(spirv::DotOp::new(lhs, rhs, cr.ty(lhs), ty.clone()));
        if let Some(acc) = acc {
            res = cr.emit(spirv::FAddOp::new(acc, res, ty));
        }
        cr.replace_values(op, &[res]);
        true
    }

    #[convert(vector::ShapeCastOp)]
    fn shape_cast<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: VectorSpirvOptions, _: vector::ShapeCastOp<'a>) -> bool {
        let Some(ops) = Cr::one_to_one(operands) else { return false };
        let Some(ty) = Self::result_ty(cr, op, 0) else { return false };
        let r = cr.rw.body[op].results[0];
        if ty == cr.rw.body[ops[0]].ty || cr.rw.body[r].ty.element_count() == Some(1) {
            cr.replace_values(op, &[ops[0]]);
            return true;
        }
        false
    }

    #[convert(vector_hand::Shuffle)]
    fn shuffle<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: VectorSpirvOptions, _: vector_hand::Shuffle<'a>) -> bool {
        let Some(ops) = Cr::one_to_one(operands) else { return false };
        let Some(ty) = Self::result_ty(cr, op, 0) else { return false };
        let mask = Self::ints(cr.rw.body[op].get("mask").as_ref());
        let orig = cr.rw.body[op].operands();
        let (n1, n2) = (Self::element_count(cr, orig[0]), Self::element_count(cr, orig[1]));
        let r = cr.rw.body[op].results[0];
        if n1 > 1 && n2 > 1 && cr.rw.body[r].ty.element_count().unwrap_or(1) > 1 {
            let v = cr.emit(spirv::VectorShuffleOp::new(ops[0], ops[1], Self::i32_array(&mask), cr.ty(ops[0]), cr.ty(ops[1]), ty));
            cr.replace_values(op, &[v]);
            return true;
        }
        let mut parts = Vec::new();
        for m in &mask {
            let (vec, i) = if *m >= n1 { (ops[1], m - n1) } else { (ops[0], *m) };
            let vt = cr.rw.body[vec].ty.clone();
            parts.push(if Self::scalar(&vt) { vec } else { Self::extract(cr, vec, i, vt.element_type().clone()) });
        }
        let v = if parts.len() == 1 { parts[0] } else { cr.gen1::<spirv::CompositeConstructOp>(&parts, ty) };
        cr.replace_values(op, &[v]);
        true
    }

    #[convert(vector::InterleaveOp)]
    fn interleave<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: VectorSpirvOptions, _: vector::InterleaveOp<'a>) -> bool {
        let Some(ops) = Cr::one_to_one(operands) else { return false };
        let Some(ty) = Self::result_ty(cr, op, 0) else { return false };
        let n = Self::element_count(cr, cr.rw.body[op].operands()[0]);
        let v = if n == 1 {
            cr.gen1::<spirv::CompositeConstructOp>(&ops, ty)
        } else {
            let idx: Vec<i64> = (0..2 * n).map(|i| (if i % 2 == 1 { n } else { 0 }) + i / 2).collect();
            cr.emit(spirv::VectorShuffleOp::new(ops[0], ops[1], Self::i32_array(&idx), cr.ty(ops[0]), cr.ty(ops[1]), ty))
        };
        cr.replace_values(op, &[v]);
        true
    }

    #[convert(vector::DeinterleaveOp)]
    fn deinterleave<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: VectorSpirvOptions, _: vector::DeinterleaveOp<'a>) -> bool {
        let Some(ops) = Cr::one_to_one(operands) else { return false };
        let Some(ty) = Self::result_ty(cr, op, 0) else { return false };
        let n = Self::element_count(cr, cr.rw.body[op].operands()[0]);
        let (a, b) = if n == 2 {
            (Self::extract(cr, ops[0], 0, ty.clone()), Self::extract(cr, ops[0], 1, ty))
        } else {
            let even: Vec<i64> = (0..n / 2).map(|i| i * 2).collect();
            let odd: Vec<i64> = (0..n / 2).map(|i| i * 2 + 1).collect();
            let a = cr.emit(spirv::VectorShuffleOp::new(ops[0], ops[0], Self::i32_array(&even), cr.ty(ops[0]), cr.ty(ops[0]), ty.clone()));
            let b = cr.emit(spirv::VectorShuffleOp::new(ops[0], ops[0], Self::i32_array(&odd), cr.ty(ops[0]), cr.ty(ops[0]), ty));
            (a, b)
        };
        cr.replace_values(op, &[a, b]);
        true
    }

    #[convert(vector::LoadOp)]
    fn load<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], o: VectorSpirvOptions, _: vector::LoadOp<'a>) -> bool {
        let Some(ops) = Cr::one_to_one(operands) else { return false };
        let mt = cr.rw.body[cr.rw.body[op].operands()[0]].ty.clone();
        let r = cr.rw.body[op].results[0];
        let Some(vt) = cr.converted(&cr.rw.body[r].ty.clone()) else { return false };
        let Some(ptr) = Self::vector_ptr(cr, &mt, ops[0], &ops[1..], &vt, o) else { return false };
        let mut data = OpData::build("spirv.Load").operands(&[ptr]);
        for (k, v) in Self::alignment(cr, op).unwrap_or_default() {
            data.set(k, v);
        }
        let v = cr.build(data, vt);
        cr.replace_values(op, &[v]);
        true
    }

    #[convert(vector::StoreOp)]
    fn store<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], o: VectorSpirvOptions, _: vector::StoreOp<'a>) -> bool {
        let Some(ops) = Cr::one_to_one(operands) else { return false };
        let mt = cr.rw.body[cr.rw.body[op].operands()[1]].ty.clone();
        let Some(vt) = cr.converted(&cr.rw.body[cr.rw.body[op].operands()[0]].ty.clone()) else { return false };
        let Some(ptr) = Self::vector_ptr(cr, &mt, ops[1], &ops[2..], &vt, o) else { return false };
        let mut data = OpData::build("spirv.Store").operands(&[ptr, ops[0]]);
        for (k, v) in Self::alignment(cr, op).unwrap_or_default() {
            data.set(k, v);
        }
        cr.replace_new(op, data, &[]);
        true
    }

    #[convert(vector::StepOp)]
    fn step<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], _: VectorSpirvOptions, _: vector::StepOp<'a>) -> bool {
        let Some(ty) = Self::result_ty(cr, op, 0) else { return false };
        let r = cr.rw.body[op].results[0];
        let n = cr.rw.body[r].ty.element_count().unwrap_or(1) as i64;
        let it = ty.element_type().clone();
        if n == 1 {
            let z = cr.spirv_int_like(&it, 0);
            cr.replace_values(op, &[z]);
            return true;
        }
        let parts: Vec<ValueId> = (0..n).map(|i| cr.spirv_const(it.clone(), Attribute::integer(i128::from(i), it.clone()))).collect();
        let v = cr.gen1::<spirv::CompositeConstructOp>(&parts, ty);
        cr.replace_values(op, &[v]);
        true
    }
}
