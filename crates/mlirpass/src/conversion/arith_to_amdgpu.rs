//! `convert-arith-to-amdgpu` (upstream `ArithToAMDGPU.cpp`): fp8 extensions and truncations as
//! amdgpu's packed conversions, f32 to f16 truncations as `rocdl.cvt.pkrtz`, scaled ones as
//! amdgpu's scaled packed conversions, as the chipset has them
//!
//! What a pattern asks of the chipset is a type parameter (`Fnuz` / `Ocp`, the fp8 types it
//! has); which patterns run is chosen by name from the chipset and the options: no state in a
//! pattern, no function pointer.

use core::marker::PhantomData;

use alloc::vec;
use alloc::vec::Vec;
use mlircontext::{ApFloat, Attribute, Const, Contains, Dim, FloatKind, OpId, Scalar, ShapedKind, Type, ValueId, SSA};
use mlirformat::{amdgpu, arith, llvm, rocdl, vector};
use moremath::Executor;

use super::_chipset::Chipset;
use crate::pass::{Options, Pass};
use crate::rewrite::{apply_greedily, Folding, GreedyConfig, Pattern, Rewriter, Rewrites, Selection};

const GFX942: Chipset = Chipset::new(9, 4, 2);
const GFX950: Chipset = Chipset::new(9, 5, 0);

fn ocp_fp8(c: Chipset) -> bool {
    (c.major == 9 && c.minor >= 5) || c.major >= 12
}

/// The fp8 types a chipset converts natively
pub trait Fp8Family {
    fn supported(t: &Type<'_>) -> bool;
}

/// gfx942's: the `FNUZ` fp8 types
pub struct Fnuz;

/// gfx950's and gfx12's: the OCP fp8 types
pub struct Ocp;

impl Fp8Family for Fnuz {
    fn supported(t: &Type<'_>) -> bool {
        matches!(t, Type::Float(FloatKind::F8E4M3FNUZ | FloatKind::F8E5M2FNUZ))
    }
}

impl Fp8Family for Ocp {
    fn supported(t: &Type<'_>) -> bool {
        matches!(t, Type::Float(FloatKind::F8E4M3FN | FloatKind::F8E5M2))
    }
}

/// The ops the patterns look at or make
pub trait AmdgpuConvRegistry<'a>:
    mlirformat::Registry<'a>
    + Contains<arith::ExtF<'a>> + Contains<arith::TruncF<'a>> + Contains<arith::ScalingExtF<'a>> + Contains<arith::ScalingTruncF<'a>> + Contains<arith::Constant<'a>> + Contains<arith::CmpF<'a>> + Contains<arith::OrI<'a>> + Contains<arith::MaximumF<'a>> + Contains<arith::MinimumF<'a>> + Contains<arith::Select<'a>>
    + Contains<amdgpu::ExtPackedFp8Op<'a>> + Contains<amdgpu::PackedTrunc2xFp8Op<'a>> + Contains<amdgpu::ScaledExtPackedOp<'a>> + Contains<amdgpu::PackedScaledTruncOp<'a>>
    + Contains<rocdl::CvtPkRtz<'a>> + Contains<llvm::PoisonOp<'a>>
    + Contains<vector::ExtractOp<'a>> + Contains<vector::InsertOp<'a>> + Contains<vector::ExtractStridedSliceOp<'a>> + Contains<vector::InsertStridedSliceOp<'a>> + Contains<vector::ShapeCastOp<'a>> + Contains<vector::BroadcastOp<'a>>
{
}

impl<'a, O> AmdgpuConvRegistry<'a> for O where
    O: mlirformat::Registry<'a>
        + Contains<arith::ExtF<'a>> + Contains<arith::TruncF<'a>> + Contains<arith::ScalingExtF<'a>> + Contains<arith::ScalingTruncF<'a>> + Contains<arith::Constant<'a>> + Contains<arith::CmpF<'a>> + Contains<arith::OrI<'a>> + Contains<arith::MaximumF<'a>> + Contains<arith::MinimumF<'a>> + Contains<arith::Select<'a>>
        + Contains<amdgpu::ExtPackedFp8Op<'a>> + Contains<amdgpu::PackedTrunc2xFp8Op<'a>> + Contains<amdgpu::ScaledExtPackedOp<'a>> + Contains<amdgpu::PackedScaledTruncOp<'a>>
        + Contains<rocdl::CvtPkRtz<'a>> + Contains<llvm::PoisonOp<'a>>
        + Contains<vector::ExtractOp<'a>> + Contains<vector::InsertOp<'a>> + Contains<vector::ExtractStridedSliceOp<'a>> + Contains<vector::InsertStridedSliceOp<'a>> + Contains<vector::ShapeCastOp<'a>> + Contains<vector::BroadcastOp<'a>>
{
}

fn largest_f64(k: FloatKind) -> Option<f64> {
    Some(match k {
        FloatKind::F8E4M3FN => 448.0,
        FloatKind::F8E4M3FNUZ => 240.0,
        FloatKind::F8E5M2 | FloatKind::F8E5M2FNUZ => 57344.0,
        k => ApFloat::largest(k, false).to_f64(),
    })
}

fn vshape<'a>(t: &Type<'a>) -> Option<(Vec<i64>, Type<'a>)> {
    match t {
        Type::Shaped(s) if s.kind == ShapedKind::Vector => Some((s.dims()?, (*s.elem).clone())),
        _ => None,
    }
}

fn vty<'a>(shape: &[i64], elem: &Type<'a>) -> Type<'a> {
    Type::vector(shape, &[], elem.clone())
}

fn zero_attr<'a>(elem: &Type<'a>) -> Attribute<'a> {
    let Type::Float(k) = elem else { return Attribute::i64(0) };
    Attribute::Float { lit: "0.000000e+00".into(), ty: Some(Type::Float(*k)) }
}

fn ty<'a, O: AmdgpuConvRegistry<'a>>(rw: &Rewriter<'_, 'a, O>, v: ValueId) -> Type<'a> {
    rw.ssa().value_type(v).clone()
}

fn vextract<'a, O: AmdgpuConvRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, v: ValueId, pos: &[i64]) -> ValueId {
    let source_ty = ty(rw, v);
    let (shape, elem) = vshape(&source_ty).expect("a vector");
    let rest = &shape[pos.len()..];
    let result = if rest.is_empty() { elem } else { vty(rest, &elem) };
    let parts = vector::ExtractOpParts { source: v, dynamic_position: Vec::new(), source_ty, dynamic_position_ty: Type::Index, result };
    rw.put(vector::ExtractOp { static_position: Attribute::dense_i64(pos) }, vector::ExtractOp::state(parts, Vec::new(), None))
}

fn vinsert<'a, O: AmdgpuConvRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, v: ValueId, dest: ValueId, pos: &[i64]) -> ValueId {
    let (value_to_store_ty, result) = (ty(rw, v), ty(rw, dest));
    let parts = vector::InsertOpParts { value_to_store: v, dest, dynamic_position: Vec::new(), value_to_store_ty, dynamic_position_ty: Type::Index, result };
    rw.put(vector::InsertOp { static_position: Attribute::dense_i64(pos) }, vector::InsertOp::state(parts, Vec::new(), None))
}

fn extract_slice<'a, O: AmdgpuConvRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, v: ValueId, offsets: &[i64], sizes: &[i64]) -> ValueId {
    let source_ty = ty(rw, v);
    let (shape, elem) = vshape(&source_ty).expect("a vector");
    let mut dims = sizes.to_vec();
    dims.extend_from_slice(&shape[sizes.len()..]);
    let strides = vec![1; offsets.len()];
    let op = vector::ExtractStridedSliceOp { offsets: Attribute::int_array(offsets), sizes: Attribute::int_array(sizes), strides: Attribute::int_array(&strides) };
    rw.put(op, vector::ExtractStridedSliceOp::state(vector::ExtractStridedSliceOpParts { source: v, source_ty, result: vty(&dims, &elem) }, Vec::new(), None))
}

fn insert_slice<'a, O: AmdgpuConvRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, v: ValueId, dest: ValueId, offsets: &[i64]) -> ValueId {
    let (value_to_store_ty, result) = (ty(rw, v), ty(rw, dest));
    let rank = vshape(&value_to_store_ty).map_or(0, |(s, _)| s.len());
    let op = vector::InsertStridedSliceOp { offsets: Attribute::int_array(offsets), strides: Attribute::int_array(&vec![1; rank]) };
    rw.put(op, vector::InsertStridedSliceOp::state(vector::InsertStridedSliceOpParts { value_to_store: v, dest, value_to_store_ty, result }, Vec::new(), None))
}

fn shape_cast<'a, O: AmdgpuConvRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, v: ValueId, result: Type<'a>) -> ValueId {
    let source_ty = ty(rw, v);
    rw.put(vector::ShapeCastOp::default(), vector::ShapeCastOp::state(vector::ShapeCastOpParts { source: v, source_ty, result }, Vec::new(), None))
}

/// A `vector.broadcast` of `v` to `vector` (upstream folds it where it can: the driver does)
fn splat<'a, O: AmdgpuConvRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, v: ValueId, vector: Type<'a>) -> ValueId {
    let source_ty = ty(rw, v);
    rw.put(vector::BroadcastOp::default(), vector::BroadcastOp::state(vector::BroadcastOpParts { source: v, source_ty, vector }, Vec::new(), None))
}

fn extf<'a, O: AmdgpuConvRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, v: ValueId, out: Type<'a>) -> ValueId {
    let in_ty = ty(rw, v);
    rw.put(arith::ExtF::default(), arith::ExtF::state(arith::ExtFParts { input: v, in_ty, out }, Vec::new(), None))
}

fn truncf<'a, O: AmdgpuConvRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, v: ValueId, out: Type<'a>) -> ValueId {
    let in_ty = ty(rw, v);
    rw.put(arith::TruncF::default(), arith::TruncF::state(arith::TruncFParts { input: v, in_ty, out }, Vec::new(), None))
}

fn cast_f32_to<'a, O: AmdgpuConvRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, des: Type<'a>, v: ValueId) -> ValueId {
    match des.element_type().bit_width().unwrap_or(32) {
        32 => v,
        b if b < 32 => truncf(rw, v, des),
        _ => extf(rw, v, des),
    }
}

fn cast_to_f32<'a, O: AmdgpuConvRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, v: ValueId) -> ValueId {
    let f32t = Type::Float(FloatKind::F32);
    match ty(rw, v).bit_width().unwrap_or(32) {
        32 => v,
        b if b < 32 => extf(rw, v, f32t),
        _ => truncf(rw, v, f32t),
    }
}

fn constant<'a, O: AmdgpuConvRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, value: Attribute<'a>, result: Type<'a>) -> ValueId {
    rw.put(arith::Constant { value }, arith::Constant::state(arith::ConstantParts { result }, Vec::new(), None))
}

fn zero<'a, O: AmdgpuConvRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, elem: &Type<'a>) -> ValueId {
    constant(rw, zero_attr(elem), elem.clone())
}

fn result_ty<'a, O: AmdgpuConvRegistry<'a>>(rw: &Rewriter<'_, 'a, O>, op: OpId) -> Type<'a> {
    ty(rw, rw.ssa().result(op, 0))
}

fn ext_packed_fp8<'a, O: AmdgpuConvRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, source: ValueId, index: i64, res: Type<'a>) -> ValueId {
    let source_ty = ty(rw, source);
    rw.put(amdgpu::ExtPackedFp8Op { index: Attribute::i32(index) }, amdgpu::ExtPackedFp8Op::state(amdgpu::ExtPackedFp8OpParts { source, source_ty, res }, Vec::new(), None))
}

/// `ExtFOnFloat8RewritePattern`
pub struct ExtFOnFloat8<K>(PhantomData<K>);

impl<'a, O: AmdgpuConvRegistry<'a>, K: Fp8Family> Pattern<'a, O> for ExtFOnFloat8<K> {
    const NAME: &'static str = "ExtFOnFloat8RewritePattern";

    fn matches(op: &O) -> bool {
        Contains::<arith::ExtF<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let input = rw.ssa().operand(op, 0);
        let in_ty = ty(rw, input);
        let vec_in = vshape(&in_ty);
        let in_elem = vec_in.as_ref().map_or(in_ty.clone(), |(_, e)| e.clone());
        if !K::supported(&in_elem) {
            return false;
        }
        let out_ty = result_ty(rw, op);
        let out_elem = out_ty.element_type().clone();
        let f32t = Type::Float(FloatKind::F32);
        rw.set_before(op);
        let Some((in_shape, in_e)) = vec_in else {
            let f = ext_packed_fp8(rw, input, 0, f32t);
            let r = cast_f32_to(rw, out_elem, f);
            rw.replace_op(op, &[r]);
            return true;
        };
        let n: i64 = in_shape.iter().product();
        let z = zero(rw, &out_elem);
        if in_shape.is_empty() {
            let sp = splat(rw, z, out_ty.clone());
            let s = vextract(rw, input, &[]);
            let e = extf(rw, s, out_elem.clone());
            let r = vinsert(rw, e, sp, &[]);
            rw.replace_op(op, &[r]);
            return true;
        }
        let mut result = splat(rw, z, vty(&[n], &out_elem));
        let mut input = input;
        let mut in_rank = in_shape.len();
        if in_rank > 1 {
            input = shape_cast(rw, input, vty(&[n], &in_e));
            in_rank = 1;
        }
        let mut i = 0;
        while i < n {
            let this = n.min(i + 4) - i;
            let slice = extract_slice(rw, input, &[i], &[this]);
            let mut j = 0;
            while j < this {
                if i + j + 1 < n {
                    let fs = ext_packed_fp8(rw, slice, j / 2, vty(&[2], &f32t));
                    let t = cast_f32_to(rw, vty(&[2], &out_elem), fs);
                    result = insert_slice(rw, t, result, &[i + j]);
                } else {
                    let f = ext_packed_fp8(rw, slice, j / 2 * 2, f32t.clone());
                    let t = cast_f32_to(rw, out_elem.clone(), f);
                    result = vinsert(rw, t, result, &[i + j]);
                }
                j += 2;
            }
            i += 4;
        }
        if in_rank != vshape(&out_ty).map_or(0, |(s, _)| s.len()) {
            result = shape_cast(rw, result, out_ty);
        }
        rw.replace_op(op, &[result]);
        true
    }
}

/// `source` clamped to the finite range of `out_elem` where it is finite (`clampInput`)
fn clamp<'a, O: AmdgpuConvRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, out_elem: &Type<'a>, source: ValueId) -> Option<ValueId> {
    let st = ty(rw, source);
    let Type::Float(sk) = st.element_type().clone() else { return None };
    let Type::Float(tk) = out_elem.clone() else { return None };
    let max = largest_f64(tk)?;
    let cst = |rw: &mut Rewriter<'_, 'a, O>, x: f64| -> Option<ValueId> {
        let s = Scalar::Float(ApFloat::from_f64(sk, x)?);
        let value: Attribute<'a> = if vshape(&st).is_some() { Const::splat(s, st.clone()).into() } else { Const::scalar(s, st.clone()).into() };
        Some(constant(rw, value, st.clone()))
    };
    let min_c = cst(rw, -max)?;
    let max_c = cst(rw, max)?;
    let inf = cst(rw, f64::INFINITY)?;
    let neg_inf = cst(rw, f64::NEG_INFINITY)?;
    let i1 = match vshape(&st) {
        Some((s, _)) => vty(&s, &Type::int(1)),
        None => Type::int(1),
    };
    let cmp = |rw: &mut Rewriter<'_, 'a, O>, pred: i64, a: ValueId, b: ValueId| {
        let mut c = arith::CmpF::default();
        // the predicate's enum is not exported: set as the property it reads from (1: oeq, 14: uno)
        let _ = mlirformat::Op::set_prop(&mut c, "predicate", Some(Attribute::i64(pred)));
        let t = ty(rw, a);
        rw.put(c, arith::CmpF::state(arith::CmpFParts { lhs: a, rhs: b, ty: t, result: i1.clone() }, Vec::new(), None))
    };
    let is_inf = cmp(rw, 1, source, inf);
    let is_neg_inf = cmp(rw, 1, source, neg_inf);
    let is_nan = cmp(rw, 14, source, source);
    let or1 = rw.put(arith::OrI::default(), arith::OrI::state(arith::OrIParts { lhs: is_inf, rhs: is_neg_inf, result: i1.clone() }, Vec::new(), None));
    let non_finite = rw.put(arith::OrI::default(), arith::OrI::state(arith::OrIParts { lhs: or1, rhs: is_nan, result: i1.clone() }, Vec::new(), None));
    let below = rw.put(arith::MaximumF::default(), arith::MaximumF::state(arith::MaximumFParts { lhs: source, rhs: min_c, result: st.clone() }, Vec::new(), None));
    let clamped = rw.put(arith::MinimumF::default(), arith::MinimumF::state(arith::MinimumFParts { lhs: below, rhs: max_c, result: st.clone() }, Vec::new(), None));
    Some(rw.put(arith::Select::default(), arith::Select::state(arith::SelectParts { condition: non_finite, true_value: source, false_value: clamped, condition_ty: i1, result: st }, Vec::new(), None)))
}

fn trunc_2x<'a, O: AmdgpuConvRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, res: &Type<'a>, a: ValueId, b: Option<ValueId>, word: i64, existing: Option<ValueId>) -> ValueId {
    let at = ty(rw, a);
    let existing: Vec<ValueId> = existing.into_iter().collect();
    let existing_ty = existing.iter().map(|v| ty(rw, *v)).collect();
    let parts = amdgpu::PackedTrunc2xFp8OpParts { source_a: a, source_b: b.into_iter().collect(), existing, source_a_ty: at.clone(), source_b_ty: at, existing_ty, res: res.clone() };
    rw.put(amdgpu::PackedTrunc2xFp8Op { word_index: Attribute::i32(word) }, amdgpu::PackedTrunc2xFp8Op::state(parts, Vec::new(), None))
}

/// `TruncFToFloat8RewritePattern`, saturating where `SAT` (`saturate-fp8-truncf`)
pub struct TruncFToFloat8<K, const SAT: bool>(PhantomData<K>);

impl<'a, O: AmdgpuConvRegistry<'a>, K: Fp8Family, const SAT: bool> Pattern<'a, O> for TruncFToFloat8<K, SAT> {
    const NAME: &'static str = "TruncFToFloat8RewritePattern";

    fn matches(op: &O) -> bool {
        Contains::<arith::TruncF<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        if rw.ssa().get::<arith::TruncF<'a>>(op).is_some_and(|t| t.roundingmode.is_some()) {
            return false;
        }
        let out_ty = result_ty(rw, op);
        let out_vec = vshape(&out_ty);
        let out_elem = out_vec.as_ref().map_or(out_ty.clone(), |(_, e)| e.clone());
        let mut input = rw.ssa().operand(op, 0);
        let in_elem = ty(rw, input).element_type().clone();
        if matches!(in_elem, Type::Float(_)) && in_elem.bit_width().is_some_and(|w| w <= 8) && SAT {
            return false;
        }
        if !K::supported(&out_elem) {
            return false;
        }
        rw.set_before(op);
        if SAT {
            let Some(c) = clamp(rw, &out_elem, input) else { return false };
            input = c;
        }
        let res4 = vty(&[4], &out_elem);
        let Some((in_shape, in_e)) = vshape(&ty(rw, input)) else {
            let f = cast_to_f32(rw, input);
            let packed = trunc_2x(rw, &res4, f, None, 0, None);
            let r = vextract(rw, packed, &[0]);
            rw.replace_op(op, &[r]);
            return true;
        };
        let Some((out_shape, _)) = out_vec else { return false };
        let n: i64 = out_shape.iter().product();
        let z = zero(rw, &out_elem);
        if out_shape.is_empty() {
            let s = vextract(rw, input, &[]);
            let t = truncf(rw, s, out_elem.clone());
            let r = vinsert(rw, t, z, &[]);
            rw.replace_op(op, &[r]);
            return true;
        }
        let mut result = splat(rw, z, vty(&[n], &out_elem));
        let mut in_rank = in_shape.len();
        if in_rank > 1 {
            input = shape_cast(rw, input, vty(&[n], &in_e));
            in_rank = 1;
        }
        let mut i = 0;
        while i < n {
            let this = n.min(i + 4) - i;
            let mut acc = None;
            let mut j = 0;
            while j < this {
                let a = vextract(rw, input, &[i + j]);
                let fa = cast_to_f32(rw, a);
                let fb = if j + 1 < this {
                    let b = vextract(rw, input, &[i + j + 1]);
                    Some(cast_to_f32(rw, b))
                } else {
                    None
                };
                acc = Some(trunc_2x(rw, &res4, fa, fb, j / 2, acc));
                j += 2;
            }
            let Some(mut part) = acc else { return false };
            if this < 4 {
                part = extract_slice(rw, part, &[0], &[this]);
            }
            result = insert_slice(rw, part, result, &[i]);
            i += 4;
        }
        if in_rank != out_shape.len() {
            result = shape_cast(rw, result, out_ty);
        }
        rw.replace_op(op, &[result]);
        true
    }
}

/// `TruncfToFloat16RewritePattern`: f32 to f16 by `rocdl.cvt.pkrtz`
pub struct TruncFToFloat16;

impl<'a, O: AmdgpuConvRegistry<'a>> Pattern<'a, O> for TruncFToFloat16 {
    const NAME: &'static str = "TruncfToFloat16RewritePattern";

    fn matches(op: &O) -> bool {
        Contains::<arith::TruncF<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let out_ty = result_ty(rw, op);
        let mut input = rw.ssa().operand(op, 0);
        let in_elem = ty(rw, input).element_type().clone();
        let out_elem = out_ty.element_type().clone();
        if out_elem != Type::Float(FloatKind::F16) || in_elem != Type::Float(FloatKind::F32) {
            return false;
        }
        let f32t = Type::Float(FloatKind::F32);
        rw.set_before(op);
        let pk = |rw: &mut Rewriter<'_, 'a, O>, a: ValueId, b: ValueId| {
            let parts = rocdl::CvtPkRtzParts { src_a: a, src_b: b, src_a_ty: ty(rw, a), src_b_ty: ty(rw, b), res: vty(&[2], &Type::Float(FloatKind::F16)) };
            rw.put(rocdl::CvtPkRtz::default(), rocdl::CvtPkRtz::state(parts, Vec::new(), None))
        };
        let poison = |rw: &mut Rewriter<'_, 'a, O>| rw.put(llvm::PoisonOp::default(), llvm::PoisonOp::state(llvm::PoisonOpParts { res: Type::Float(FloatKind::F32) }, Vec::new(), None));
        let Some((in_shape, in_e)) = vshape(&ty(rw, input)) else {
            let b = poison(rw);
            let p = pk(rw, input, b);
            let r = vextract(rw, p, &[0]);
            rw.replace_op(op, &[r]);
            return true;
        };
        let Some((out_shape, _)) = vshape(&out_ty) else { return false };
        let n: i64 = out_shape.iter().product();
        let z = zero(rw, &out_elem);
        let mut result = splat(rw, z, out_ty.clone());
        let mut in_rank = in_shape.len();
        if in_rank > 1 {
            input = shape_cast(rw, input, vty(&[n], &in_e));
            in_rank = 1;
        }
        let _ = &f32t;
        let mut i = 0;
        while i < n {
            let this = n.min(i + 2) - i;
            let a = vextract(rw, input, &[i]);
            let mut b = poison(rw);
            if this == 2 {
                b = vextract(rw, input, &[i + 1]);
            }
            let p = pk(rw, a, b);
            let part = extract_slice(rw, p, &[0], &[this]);
            result = insert_slice(rw, part, result, &[i]);
            i += 2;
        }
        if in_rank != out_shape.len() {
            result = shape_cast(rw, result, out_ty);
        }
        rw.replace_op(op, &[result]);
        true
    }
}

/// The vector a scale was shaped or broadcast from
fn original_vector<'a, O: AmdgpuConvRegistry<'a>>(rw: &Rewriter<'_, 'a, O>, mut v: ValueId) -> ValueId {
    let ssa = rw.ssa();
    while let Some(d) = ssa.defining_op(v) {
        if ssa.is::<vector::ShapeCastOp<'a>>(d) {
            v = ssa.operand(d, 0);
        } else if ssa.is::<vector::BroadcastOp<'a>>(d) {
            v = ssa.operand(d, 0);
            break;
        } else {
            break;
        }
    }
    v
}

/// `ScalingExtFRewritePattern` (`EXT`) and `ScalingTruncFRewritePattern`
pub struct Scaling<const EXT: bool>;

impl<'a, O: AmdgpuConvRegistry<'a>, const EXT: bool> Pattern<'a, O> for Scaling<EXT> {
    const NAME: &'static str = if EXT { "ScalingExtFRewritePattern" } else { "ScalingTruncFRewritePattern" };

    fn matches(op: &O) -> bool {
        if EXT { Contains::<arith::ScalingExtF<'a>>::as_op(op).is_some() } else { Contains::<arith::ScalingTruncF<'a>>::as_op(op).is_some() }
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let ext = EXT;
        let (input, scale_orig) = (rw.ssa().operand(op, 0), rw.ssa().operand(op, 1));
        let out_ty = result_ty(rw, op);
        let in_ty = ty(rw, input);
        let in_elem = in_ty.element_type().clone();
        let out_elem = out_ty.element_type().clone();
        let scale_ty = ty(rw, scale_orig);
        let tensor = |t: &Type<'_>| matches!(t, Type::Shaped(s) if s.kind == ShapedKind::Tensor && s.shape.is_some());
        let scalable = matches!(&out_ty, Type::Shaped(s) if s.shape.as_ref().is_some_and(|d| d.iter().any(|x| matches!(x, Dim::Scalable(_)))));
        if scalable || tensor(&out_ty) || tensor(&in_ty) || tensor(&scale_ty) {
            return false;
        }
        let f32t = Type::Float(FloatKind::F32);
        rw.set_before(op);
        let mut scale = scale_orig;
        let scale_f32 = match vshape(&scale_ty) {
            Some((s, _)) => vty(&s, &f32t),
            None => f32t.clone(),
        };
        match scale_ty.element_type().bit_width().unwrap_or(32) {
            b if b < 32 => scale = extf(rw, scale, scale_f32),
            b if b > 32 => scale = truncf(rw, scale, scale_f32),
            _ => {}
        }
        let (in_bits, out_bits) = (in_elem.bit_width().unwrap_or(8) as i64, out_elem.bit_width().unwrap_or(8) as i64);
        let (in_width, out_width) = if ext { (32 / in_bits, 2) } else { (2, 32 / out_bits) };
        let res_ty = vty(&[if ext { 2 } else { out_width }], &out_elem);
        let ext_op = |rw: &mut Rewriter<'_, 'a, O>, src: ValueId, s: ValueId, index: i64, existing: Option<ValueId>| {
            let (source_ty, scale_ty) = (ty(rw, src), ty(rw, s));
            if ext {
                let parts = amdgpu::ScaledExtPackedOpParts { source: src, scale: s, source_ty, scale_ty, res: res_ty.clone() };
                rw.put(amdgpu::ScaledExtPackedOp { index: Attribute::i32(index) }, amdgpu::ScaledExtPackedOp::state(parts, Vec::new(), None))
            } else {
                let existing: Vec<ValueId> = existing.into_iter().collect();
                let existing_ty = existing.iter().map(|v| ty(rw, *v)).collect();
                let parts = amdgpu::PackedScaledTruncOpParts { source: src, scale: s, existing, source_ty, scale_ty, existing_ty, res: res_ty.clone() };
                rw.put(amdgpu::PackedScaledTruncOp { index: Attribute::i32(index) }, amdgpu::PackedScaledTruncOp::state(parts, Vec::new(), None))
            }
        };
        let Some((in_shape, _)) = vshape(&in_ty) else {
            if !ext {
                let _ = zero(rw, &out_elem);
            }
            let cast = splat(rw, input, vty(&[1], &in_elem));
            let r = ext_op(rw, cast, scale, 0, None);
            let r = vextract(rw, r, &[0]);
            rw.replace_op(op, &[r]);
            return true;
        };
        let z = zero(rw, &out_elem);
        let orig = original_vector(rw, scale_orig);
        let mut scale_shape = vshape(&ty(rw, orig)).map(|(s, _)| s).unwrap_or_default();
        scale_shape.resize(in_shape.len(), 1);
        let ratio: Vec<i64> = in_shape.iter().zip(&scale_shape).map(|(a, b)| if *b != 0 && a % b == 0 { a / b } else { 1 }).collect();
        let block: i64 = ratio.iter().product();
        let mut result = splat(rw, z, out_ty.clone());
        let counts: Vec<i64> = in_shape.iter().zip(&ratio).map(|(a, r)| a / r).collect();
        let tiles: i64 = counts.iter().product();
        for t in 0..tiles {
            let mut rest = t;
            let mut offsets = vec![0; in_shape.len()];
            for d in (0..in_shape.len()).rev() {
                offsets[d] = (rest % counts[d]) * ratio[d];
                rest /= counts[d];
            }
            let blk = extract_slice(rw, input, &offsets, &ratio);
            let blk1 = shape_cast(rw, blk, vty(&[block], &in_elem));
            let uniform = vextract(rw, scale, &offsets);
            let mut blk_res = splat(rw, z, vty(&[block], &out_elem));
            let mut i = 0;
            while i < block {
                if ext {
                    let in_w = in_width.min(block - i);
                    let slice = extract_slice(rw, blk1, &[i], &[in_w]);
                    let mut j = 0;
                    while j < in_w {
                        let out_w = out_width.min(in_w - j);
                        let mut e = ext_op(rw, slice, uniform, j / out_width, None);
                        if out_w < out_width {
                            e = extract_slice(rw, e, &[0], &[out_w]);
                        }
                        blk_res = insert_slice(rw, e, blk_res, &[i + j]);
                        j += out_w;
                    }
                    i += in_w;
                } else {
                    let out_w = out_width.min(block - i);
                    let mut tr = if out_w <= in_width {
                        let slice = extract_slice(rw, blk1, &[i], &[out_w]);
                        ext_op(rw, slice, uniform, 0, None)
                    } else {
                        let mut acc = splat(rw, z, res_ty.clone());
                        let mut j = 0;
                        while j < out_w {
                            let in_w = in_width.min(out_w - j);
                            let slice = extract_slice(rw, blk1, &[i + j], &[in_w]);
                            acc = ext_op(rw, slice, uniform, j / in_width, Some(acc));
                            j += in_width;
                        }
                        acc
                    };
                    if out_w != out_width {
                        tr = extract_slice(rw, tr, &[0], &[out_w]);
                    }
                    blk_res = insert_slice(rw, tr, blk_res, &[i]);
                    i += out_w;
                }
            }
            let cast = shape_cast(rw, blk_res, vty(&ratio, &out_elem));
            result = insert_slice(rw, cast, result, &offsets);
        }
        rw.replace_op(op, &[result]);
        true
    }
}

/// The patterns of fp8 family `K`, saturating truncation where `SAT`
type Patterns<K, const SAT: bool> = (ExtFOnFloat8<K>, (TruncFToFloat8<K, SAT>, (TruncFToFloat16, (Scaling<true>, (Scaling<false>, ())))));

fn run_with<'a, O: Rewrites<'a> + AmdgpuConvRegistry<'a>, K: Fp8Family, const SAT: bool>(ssa: &mut SSA<'a, O>, op: OpId, keep: impl FnMut(&str) -> bool) {
    let patterns: Selection<'a, O, Patterns<K, SAT>> = Selection::filtered(keep);
    // (upstream simplifies regions aggressively here; the SSA driver has no such option yet)
    let _ = apply_greedily::<O, _, Folding>(ssa, op, &patterns, &GreedyConfig::default());
}

/// `convert-arith-to-amdgpu`: options `chipset` (`gfx000` by default), `saturate-fp8-truncf`,
/// `allow-packed-f16-round-to-zero`
pub struct ConvertArithToAmdgpu;

impl<'a, O: Rewrites<'a> + AmdgpuConvRegistry<'a>, X: Executor + Sync> Pass<'a, O, X> for ConvertArithToAmdgpu {
    const NAME: &'static str = "convert-arith-to-amdgpu";
    const OPTIONS: &'static [&'static str] = &["chipset", "saturate-fp8-truncf", "allow-packed-f16-round-to-zero"];

    fn run(ssa: &mut SSA<'a, O>, op: OpId, options: &Options<'_>, _: &X) -> Result<(), mlircontext::Error> {
        let name = options.get("chipset").unwrap_or("gfx000");
        let chipset = Chipset::try_from(name).map_err(|_| mlircontext::Error(alloc::format!("Invalid chipset name: {name}")))?;
        let flag = |k: &str| matches!(options.get(k), Some("" | "true" | "1"));
        let (saturate, f16_rtz) = (flag("saturate-fp8-truncf"), flag("allow-packed-f16-round-to-zero"));
        let (fnuz, ocp, scaled) = (chipset == GFX942, ocp_fp8(chipset), chipset == GFX950);
        let keep = |n: &str| match n {
            "ExtFOnFloat8RewritePattern" | "TruncFToFloat8RewritePattern" => fnuz || ocp,
            "TruncfToFloat16RewritePattern" => f16_rtz,
            _ => scaled,
        };
        match (fnuz, saturate) {
            (true, true) => run_with::<O, Fnuz, true>(ssa, op, keep),
            (true, false) => run_with::<O, Fnuz, false>(ssa, op, keep),
            (false, true) => run_with::<O, Ocp, true>(ssa, op, keep),
            (false, false) => run_with::<O, Ocp, false>(ssa, op, keep),
        }
        Ok(())
    }
}
