//! `convert-math-to-libm` (upstream `MathToLibm.cpp`): math ops of `f32` / `f64` calls of libm,
//! vectors of them unrolled into scalars first (`VecOpToScalarOp`), `f16` / `bf16` ones made
//! `f32` around the call (`PromoteOpToF32`)

use core::marker::PhantomData;

use alloc::vec::Vec;
use mlircontext::{Attribute, Const, Contains, FloatKind, Mapping, OpId, Scalar, Type, ValueId, SSA};
use mlirformat::{arith, func, math, vector};
use moremath::Executor;

use super::_libm;
use crate::pass::{Options, Pass};
use crate::rewrite::{apply_partial_conversion, InDialect, Pattern, Rewriter, Selection};

/// A math op libm has a function of: its f32 and f64 names (`"sinf,sin"`)
pub trait LibmFn {
    const NAMES: &'static str;
    const CALL: &'static str;
    const UNROLL: &'static str;
    const PROMOTE: &'static str;
}

impl LibmFn for math::AbsF<'_> {
    const NAMES: &'static str = "fabsf,fabs";
    const CALL: &'static str = "ScalarOpToLibmCall<math.absf>";
    const UNROLL: &'static str = "VecOpToScalarOp<math.absf>";
    const PROMOTE: &'static str = "PromoteOpToF32<math.absf>";
}

impl LibmFn for math::AcosOp<'_> {
    const NAMES: &'static str = "acosf,acos";
    const CALL: &'static str = "ScalarOpToLibmCall<math.acos>";
    const UNROLL: &'static str = "VecOpToScalarOp<math.acos>";
    const PROMOTE: &'static str = "PromoteOpToF32<math.acos>";
}

impl LibmFn for math::AcoshOp<'_> {
    const NAMES: &'static str = "acoshf,acosh";
    const CALL: &'static str = "ScalarOpToLibmCall<math.acosh>";
    const UNROLL: &'static str = "VecOpToScalarOp<math.acosh>";
    const PROMOTE: &'static str = "PromoteOpToF32<math.acosh>";
}

impl LibmFn for math::AsinOp<'_> {
    const NAMES: &'static str = "asinf,asin";
    const CALL: &'static str = "ScalarOpToLibmCall<math.asin>";
    const UNROLL: &'static str = "VecOpToScalarOp<math.asin>";
    const PROMOTE: &'static str = "PromoteOpToF32<math.asin>";
}

impl LibmFn for math::AsinhOp<'_> {
    const NAMES: &'static str = "asinhf,asinh";
    const CALL: &'static str = "ScalarOpToLibmCall<math.asinh>";
    const UNROLL: &'static str = "VecOpToScalarOp<math.asinh>";
    const PROMOTE: &'static str = "PromoteOpToF32<math.asinh>";
}

impl LibmFn for math::Atan2Op<'_> {
    const NAMES: &'static str = "atan2f,atan2";
    const CALL: &'static str = "ScalarOpToLibmCall<math.atan2>";
    const UNROLL: &'static str = "VecOpToScalarOp<math.atan2>";
    const PROMOTE: &'static str = "PromoteOpToF32<math.atan2>";
}

impl LibmFn for math::AtanOp<'_> {
    const NAMES: &'static str = "atanf,atan";
    const CALL: &'static str = "ScalarOpToLibmCall<math.atan>";
    const UNROLL: &'static str = "VecOpToScalarOp<math.atan>";
    const PROMOTE: &'static str = "PromoteOpToF32<math.atan>";
}

impl LibmFn for math::AtanhOp<'_> {
    const NAMES: &'static str = "atanhf,atanh";
    const CALL: &'static str = "ScalarOpToLibmCall<math.atanh>";
    const UNROLL: &'static str = "VecOpToScalarOp<math.atanh>";
    const PROMOTE: &'static str = "PromoteOpToF32<math.atanh>";
}

impl LibmFn for math::CbrtOp<'_> {
    const NAMES: &'static str = "cbrtf,cbrt";
    const CALL: &'static str = "ScalarOpToLibmCall<math.cbrt>";
    const UNROLL: &'static str = "VecOpToScalarOp<math.cbrt>";
    const PROMOTE: &'static str = "PromoteOpToF32<math.cbrt>";
}

impl LibmFn for math::CeilOp<'_> {
    const NAMES: &'static str = "ceilf,ceil";
    const CALL: &'static str = "ScalarOpToLibmCall<math.ceil>";
    const UNROLL: &'static str = "VecOpToScalarOp<math.ceil>";
    const PROMOTE: &'static str = "PromoteOpToF32<math.ceil>";
}

impl LibmFn for math::CosOp<'_> {
    const NAMES: &'static str = "cosf,cos";
    const CALL: &'static str = "ScalarOpToLibmCall<math.cos>";
    const UNROLL: &'static str = "VecOpToScalarOp<math.cos>";
    const PROMOTE: &'static str = "PromoteOpToF32<math.cos>";
}

impl LibmFn for math::CoshOp<'_> {
    const NAMES: &'static str = "coshf,cosh";
    const CALL: &'static str = "ScalarOpToLibmCall<math.cosh>";
    const UNROLL: &'static str = "VecOpToScalarOp<math.cosh>";
    const PROMOTE: &'static str = "PromoteOpToF32<math.cosh>";
}

impl LibmFn for math::ErfOp<'_> {
    const NAMES: &'static str = "erff,erf";
    const CALL: &'static str = "ScalarOpToLibmCall<math.erf>";
    const UNROLL: &'static str = "VecOpToScalarOp<math.erf>";
    const PROMOTE: &'static str = "PromoteOpToF32<math.erf>";
}

impl LibmFn for math::ErfcOp<'_> {
    const NAMES: &'static str = "erfcf,erfc";
    const CALL: &'static str = "ScalarOpToLibmCall<math.erfc>";
    const UNROLL: &'static str = "VecOpToScalarOp<math.erfc>";
    const PROMOTE: &'static str = "PromoteOpToF32<math.erfc>";
}

impl LibmFn for math::ExpOp<'_> {
    const NAMES: &'static str = "expf,exp";
    const CALL: &'static str = "ScalarOpToLibmCall<math.exp>";
    const UNROLL: &'static str = "VecOpToScalarOp<math.exp>";
    const PROMOTE: &'static str = "PromoteOpToF32<math.exp>";
}

impl LibmFn for math::Exp2Op<'_> {
    const NAMES: &'static str = "exp2f,exp2";
    const CALL: &'static str = "ScalarOpToLibmCall<math.exp2>";
    const UNROLL: &'static str = "VecOpToScalarOp<math.exp2>";
    const PROMOTE: &'static str = "PromoteOpToF32<math.exp2>";
}

impl LibmFn for math::ExpM1Op<'_> {
    const NAMES: &'static str = "expm1f,expm1";
    const CALL: &'static str = "ScalarOpToLibmCall<math.expm1>";
    const UNROLL: &'static str = "VecOpToScalarOp<math.expm1>";
    const PROMOTE: &'static str = "PromoteOpToF32<math.expm1>";
}

impl LibmFn for math::FloorOp<'_> {
    const NAMES: &'static str = "floorf,floor";
    const CALL: &'static str = "ScalarOpToLibmCall<math.floor>";
    const UNROLL: &'static str = "VecOpToScalarOp<math.floor>";
    const PROMOTE: &'static str = "PromoteOpToF32<math.floor>";
}

impl LibmFn for math::FmaOp<'_> {
    const NAMES: &'static str = "fmaf,fma";
    const CALL: &'static str = "ScalarOpToLibmCall<math.fma>";
    const UNROLL: &'static str = "VecOpToScalarOp<math.fma>";
    const PROMOTE: &'static str = "PromoteOpToF32<math.fma>";
}

impl LibmFn for math::LogOp<'_> {
    const NAMES: &'static str = "logf,log";
    const CALL: &'static str = "ScalarOpToLibmCall<math.log>";
    const UNROLL: &'static str = "VecOpToScalarOp<math.log>";
    const PROMOTE: &'static str = "PromoteOpToF32<math.log>";
}

impl LibmFn for math::Log2Op<'_> {
    const NAMES: &'static str = "log2f,log2";
    const CALL: &'static str = "ScalarOpToLibmCall<math.log2>";
    const UNROLL: &'static str = "VecOpToScalarOp<math.log2>";
    const PROMOTE: &'static str = "PromoteOpToF32<math.log2>";
}

impl LibmFn for math::Log10Op<'_> {
    const NAMES: &'static str = "log10f,log10";
    const CALL: &'static str = "ScalarOpToLibmCall<math.log10>";
    const UNROLL: &'static str = "VecOpToScalarOp<math.log10>";
    const PROMOTE: &'static str = "PromoteOpToF32<math.log10>";
}

impl LibmFn for math::Log1pOp<'_> {
    const NAMES: &'static str = "log1pf,log1p";
    const CALL: &'static str = "ScalarOpToLibmCall<math.log1p>";
    const UNROLL: &'static str = "VecOpToScalarOp<math.log1p>";
    const PROMOTE: &'static str = "PromoteOpToF32<math.log1p>";
}

impl LibmFn for math::PowFOp<'_> {
    const NAMES: &'static str = "powf,pow";
    const CALL: &'static str = "ScalarOpToLibmCall<math.powf>";
    const UNROLL: &'static str = "VecOpToScalarOp<math.powf>";
    const PROMOTE: &'static str = "PromoteOpToF32<math.powf>";
}

impl LibmFn for math::RoundEvenOp<'_> {
    const NAMES: &'static str = "roundevenf,roundeven";
    const CALL: &'static str = "ScalarOpToLibmCall<math.roundeven>";
    const UNROLL: &'static str = "VecOpToScalarOp<math.roundeven>";
    const PROMOTE: &'static str = "PromoteOpToF32<math.roundeven>";
}

impl LibmFn for math::RoundOp<'_> {
    const NAMES: &'static str = "roundf,round";
    const CALL: &'static str = "ScalarOpToLibmCall<math.round>";
    const UNROLL: &'static str = "VecOpToScalarOp<math.round>";
    const PROMOTE: &'static str = "PromoteOpToF32<math.round>";
}

impl LibmFn for math::SinOp<'_> {
    const NAMES: &'static str = "sinf,sin";
    const CALL: &'static str = "ScalarOpToLibmCall<math.sin>";
    const UNROLL: &'static str = "VecOpToScalarOp<math.sin>";
    const PROMOTE: &'static str = "PromoteOpToF32<math.sin>";
}

impl LibmFn for math::SinhOp<'_> {
    const NAMES: &'static str = "sinhf,sinh";
    const CALL: &'static str = "ScalarOpToLibmCall<math.sinh>";
    const UNROLL: &'static str = "VecOpToScalarOp<math.sinh>";
    const PROMOTE: &'static str = "PromoteOpToF32<math.sinh>";
}

impl LibmFn for math::SqrtOp<'_> {
    const NAMES: &'static str = "sqrtf,sqrt";
    const CALL: &'static str = "ScalarOpToLibmCall<math.sqrt>";
    const UNROLL: &'static str = "VecOpToScalarOp<math.sqrt>";
    const PROMOTE: &'static str = "PromoteOpToF32<math.sqrt>";
}

impl LibmFn for math::RsqrtOp<'_> {
    const NAMES: &'static str = "rsqrtf,rsqrt";
    const CALL: &'static str = "ScalarOpToLibmCall<math.rsqrt>";
    const UNROLL: &'static str = "VecOpToScalarOp<math.rsqrt>";
    const PROMOTE: &'static str = "PromoteOpToF32<math.rsqrt>";
}

impl LibmFn for math::TanOp<'_> {
    const NAMES: &'static str = "tanf,tan";
    const CALL: &'static str = "ScalarOpToLibmCall<math.tan>";
    const UNROLL: &'static str = "VecOpToScalarOp<math.tan>";
    const PROMOTE: &'static str = "PromoteOpToF32<math.tan>";
}

impl LibmFn for math::TanhOp<'_> {
    const NAMES: &'static str = "tanhf,tanh";
    const CALL: &'static str = "ScalarOpToLibmCall<math.tanh>";
    const UNROLL: &'static str = "VecOpToScalarOp<math.tanh>";
    const PROMOTE: &'static str = "PromoteOpToF32<math.tanh>";
}

impl LibmFn for math::TruncOp<'_> {
    const NAMES: &'static str = "truncf,trunc";
    const CALL: &'static str = "ScalarOpToLibmCall<math.trunc>";
    const UNROLL: &'static str = "VecOpToScalarOp<math.trunc>";
    const PROMOTE: &'static str = "PromoteOpToF32<math.trunc>";
}

/// mlirformat's registry with what the conversion makes
pub trait LibmRegistry<'a>: mlirformat::Registry<'a> + Contains<func::FuncOp<'a>> + Contains<func::Call<'a>> + Contains<arith::Constant<'a>> + Contains<arith::ExtF<'a>> + Contains<arith::TruncF<'a>> + Contains<vector::ExtractOp<'a>> + Contains<vector::InsertOp<'a>> + mlirformat::Embed<math::MathDialect<'a>> {}

impl<'a, O> LibmRegistry<'a> for O where O: mlirformat::Registry<'a> + Contains<func::FuncOp<'a>> + Contains<func::Call<'a>> + Contains<arith::Constant<'a>> + Contains<arith::ExtF<'a>> + Contains<arith::TruncF<'a>> + Contains<vector::ExtractOp<'a>> + Contains<vector::InsertOp<'a>> + mlirformat::Embed<math::MathDialect<'a>> {}

fn result_ty<'a, O: mlircontext::Registry>(ssa: &SSA<'a, O>, op: OpId) -> Option<Type<'a>> {
    ssa.results(op).first().map(|v| ssa.value_type(*v).clone())
}

/// A copy of `op` before it of the operands `operands` and the result type `ty`
fn remake<'a, O: LibmRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, op: OpId, operands: &[ValueId], ty: &Type<'a>) -> ValueId {
    let mut map = Mapping::default();
    let old: Vec<ValueId> = rw.ssa().operands(op).to_vec();
    for (o, n) in old.iter().zip(operands) {
        map.map_value(*o, *n);
    }
    let made = rw.clone_op(op, &mut map);
    let v = rw.ssa().result(made, 0);
    let ty = ty.clone();
    rw.modify(made, |s| s.set_value_type(v, ty));
    v
}

/// `ScalarOpToLibmCall`: an op of `f32` / `f64` a call of libm
pub struct ScalarOpToLibmCall<T>(PhantomData<T>);

impl<'a, O: LibmRegistry<'a> + Contains<T>, T: LibmFn> Pattern<'a, O> for ScalarOpToLibmCall<T> {
    const NAME: &'static str = T::CALL;

    fn matches(op: &O) -> bool {
        Contains::<T>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let Some(ty) = result_ty(rw.ssa(), op) else { return false };
        _libm::call(rw, op, T::NAMES, _libm::double(&ty), true)
    }
}

/// `VecOpToScalarOp`: an op of a vector one per element, put back together
pub struct VecOpToScalarOp<T>(PhantomData<T>);

impl<'a, O: LibmRegistry<'a> + Contains<T>, T: LibmFn> Pattern<'a, O> for VecOpToScalarOp<T> {
    const NAME: &'static str = T::UNROLL;

    fn matches(op: &O) -> bool {
        Contains::<T>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let Some(ty) = result_ty(rw.ssa(), op) else { return false };
        let Type::Shaped(s) = &ty else { return false };
        if s.kind != mlircontext::ShapedKind::Vector {
            return false;
        }
        let Some(shape) = ty.dims() else { return false };
        if shape.iter().any(|d| *d < 0) {
            return false;
        }
        let elem: Type<'a> = (*s.elem).clone();
        let Some(zero) = Scalar::zero(&elem).map(|z| Const::splat(z, ty.clone())) else { return false };
        rw.set_before(op);
        let mut result = rw.put(arith::Constant { value: Attribute::from(zero) }, arith::Constant::state(arith::ConstantParts { result: ty.clone() }, Vec::new(), None));
        let operands: Vec<ValueId> = rw.ssa().operands(op).to_vec();
        let count: i64 = shape.iter().product();
        for linear in 0..count {
            let mut pos = Vec::new();
            let mut rest = linear;
            for i in 0..shape.len() {
                let stride: i64 = shape[i + 1..].iter().product();
                pos.push(rest / stride);
                rest %= stride;
            }
            let scalars: Vec<ValueId> = operands
                .iter()
                .map(|v| {
                    let source_ty = rw.ssa().value_type(*v).clone();
                    let e = vector::ExtractOp { static_position: Attribute::dense_i64(&pos) };
                    let parts = vector::ExtractOpParts { source: *v, dynamic_position: Vec::new(), source_ty, dynamic_position_ty: Type::Index, result: elem.clone() };
                    rw.put(e, vector::ExtractOp::state(parts, Vec::new(), None))
                })
                .collect();
            let s = remake(rw, op, &scalars, &elem);
            let i = vector::InsertOp { static_position: Attribute::dense_i64(&pos) };
            let parts = vector::InsertOpParts { value_to_store: s, dest: result, dynamic_position: Vec::new(), value_to_store_ty: elem.clone(), dynamic_position_ty: Type::Index, result: ty.clone() };
            result = rw.put(i, vector::InsertOp::state(parts, Vec::new(), None));
        }
        rw.replace_op(op, &[result]);
        true
    }
}

/// `PromoteOpToF32`: an op of `f16` / `bf16` one of `f32` between `arith.extf` and `arith.truncf`
pub struct PromoteOpToF32<T>(PhantomData<T>);

impl<'a, O: LibmRegistry<'a> + Contains<T>, T: LibmFn> Pattern<'a, O> for PromoteOpToF32<T> {
    const NAME: &'static str = T::PROMOTE;

    fn matches(op: &O) -> bool {
        Contains::<T>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let Some(ty) = result_ty(rw.ssa(), op) else { return false };
        if !matches!(ty, Type::Float(FloatKind::F16 | FloatKind::BF16)) {
            return false;
        }
        let f32 = Type::Float(FloatKind::F32);
        let operands: Vec<ValueId> = rw.ssa().operands(op).to_vec();
        rw.set_before(op);
        let ext: Vec<ValueId> = operands
            .iter()
            .map(|v| {
                let in_ty = rw.ssa().value_type(*v).clone();
                rw.put(arith::ExtF::default(), arith::ExtF::state(arith::ExtFParts { input: *v, in_ty, out: f32.clone() }, Vec::new(), None))
            })
            .collect();
        let r = remake(rw, op, &ext, &f32);
        let parts = arith::TruncFParts { input: r, in_ty: f32, out: ty };
        rw.replace_with(op, arith::TruncF::default(), arith::TruncF::state(parts, Vec::new(), None));
        true
    }
}

/// Every pattern of the conversion
pub type MathToLibmPatterns<'a> = (VecOpToScalarOp<math::AbsF<'a>>, (PromoteOpToF32<math::AbsF<'a>>, (ScalarOpToLibmCall<math::AbsF<'a>>, (VecOpToScalarOp<math::AcosOp<'a>>, (PromoteOpToF32<math::AcosOp<'a>>, (ScalarOpToLibmCall<math::AcosOp<'a>>, (VecOpToScalarOp<math::AcoshOp<'a>>, (PromoteOpToF32<math::AcoshOp<'a>>, (ScalarOpToLibmCall<math::AcoshOp<'a>>, (VecOpToScalarOp<math::AsinOp<'a>>, (PromoteOpToF32<math::AsinOp<'a>>, (ScalarOpToLibmCall<math::AsinOp<'a>>, (VecOpToScalarOp<math::AsinhOp<'a>>, (PromoteOpToF32<math::AsinhOp<'a>>, (ScalarOpToLibmCall<math::AsinhOp<'a>>, (VecOpToScalarOp<math::Atan2Op<'a>>, (PromoteOpToF32<math::Atan2Op<'a>>, (ScalarOpToLibmCall<math::Atan2Op<'a>>, (VecOpToScalarOp<math::AtanOp<'a>>, (PromoteOpToF32<math::AtanOp<'a>>, (ScalarOpToLibmCall<math::AtanOp<'a>>, (VecOpToScalarOp<math::AtanhOp<'a>>, (PromoteOpToF32<math::AtanhOp<'a>>, (ScalarOpToLibmCall<math::AtanhOp<'a>>, (VecOpToScalarOp<math::CbrtOp<'a>>, (PromoteOpToF32<math::CbrtOp<'a>>, (ScalarOpToLibmCall<math::CbrtOp<'a>>, (VecOpToScalarOp<math::CeilOp<'a>>, (PromoteOpToF32<math::CeilOp<'a>>, (ScalarOpToLibmCall<math::CeilOp<'a>>, (VecOpToScalarOp<math::CosOp<'a>>, (PromoteOpToF32<math::CosOp<'a>>, (ScalarOpToLibmCall<math::CosOp<'a>>, (VecOpToScalarOp<math::CoshOp<'a>>, (PromoteOpToF32<math::CoshOp<'a>>, (ScalarOpToLibmCall<math::CoshOp<'a>>, (VecOpToScalarOp<math::ErfOp<'a>>, (PromoteOpToF32<math::ErfOp<'a>>, (ScalarOpToLibmCall<math::ErfOp<'a>>, (VecOpToScalarOp<math::ErfcOp<'a>>, (PromoteOpToF32<math::ErfcOp<'a>>, (ScalarOpToLibmCall<math::ErfcOp<'a>>, (VecOpToScalarOp<math::ExpOp<'a>>, (PromoteOpToF32<math::ExpOp<'a>>, (ScalarOpToLibmCall<math::ExpOp<'a>>, (VecOpToScalarOp<math::Exp2Op<'a>>, (PromoteOpToF32<math::Exp2Op<'a>>, (ScalarOpToLibmCall<math::Exp2Op<'a>>, (VecOpToScalarOp<math::ExpM1Op<'a>>, (PromoteOpToF32<math::ExpM1Op<'a>>, (ScalarOpToLibmCall<math::ExpM1Op<'a>>, (VecOpToScalarOp<math::FloorOp<'a>>, (PromoteOpToF32<math::FloorOp<'a>>, (ScalarOpToLibmCall<math::FloorOp<'a>>, (VecOpToScalarOp<math::FmaOp<'a>>, (PromoteOpToF32<math::FmaOp<'a>>, (ScalarOpToLibmCall<math::FmaOp<'a>>, (VecOpToScalarOp<math::LogOp<'a>>, (PromoteOpToF32<math::LogOp<'a>>, (ScalarOpToLibmCall<math::LogOp<'a>>, (VecOpToScalarOp<math::Log2Op<'a>>, (PromoteOpToF32<math::Log2Op<'a>>, (ScalarOpToLibmCall<math::Log2Op<'a>>, (VecOpToScalarOp<math::Log10Op<'a>>, (PromoteOpToF32<math::Log10Op<'a>>, (ScalarOpToLibmCall<math::Log10Op<'a>>, (VecOpToScalarOp<math::Log1pOp<'a>>, (PromoteOpToF32<math::Log1pOp<'a>>, (ScalarOpToLibmCall<math::Log1pOp<'a>>, (VecOpToScalarOp<math::PowFOp<'a>>, (PromoteOpToF32<math::PowFOp<'a>>, (ScalarOpToLibmCall<math::PowFOp<'a>>, (VecOpToScalarOp<math::RoundEvenOp<'a>>, (PromoteOpToF32<math::RoundEvenOp<'a>>, (ScalarOpToLibmCall<math::RoundEvenOp<'a>>, (VecOpToScalarOp<math::RoundOp<'a>>, (PromoteOpToF32<math::RoundOp<'a>>, (ScalarOpToLibmCall<math::RoundOp<'a>>, (VecOpToScalarOp<math::SinOp<'a>>, (PromoteOpToF32<math::SinOp<'a>>, (ScalarOpToLibmCall<math::SinOp<'a>>, (VecOpToScalarOp<math::SinhOp<'a>>, (PromoteOpToF32<math::SinhOp<'a>>, (ScalarOpToLibmCall<math::SinhOp<'a>>, (VecOpToScalarOp<math::SqrtOp<'a>>, (PromoteOpToF32<math::SqrtOp<'a>>, (ScalarOpToLibmCall<math::SqrtOp<'a>>, (VecOpToScalarOp<math::RsqrtOp<'a>>, (PromoteOpToF32<math::RsqrtOp<'a>>, (ScalarOpToLibmCall<math::RsqrtOp<'a>>, (VecOpToScalarOp<math::TanOp<'a>>, (PromoteOpToF32<math::TanOp<'a>>, (ScalarOpToLibmCall<math::TanOp<'a>>, (VecOpToScalarOp<math::TanhOp<'a>>, (PromoteOpToF32<math::TanhOp<'a>>, (ScalarOpToLibmCall<math::TanhOp<'a>>, (VecOpToScalarOp<math::TruncOp<'a>>, (PromoteOpToF32<math::TruncOp<'a>>, (ScalarOpToLibmCall<math::TruncOp<'a>>, ())))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))));

/// `convert-math-to-libm`, on a `builtin.module`: every math op converted (upstream marks the
/// math dialect illegal)
pub struct ConvertMathToLibm;

impl<'a, O: LibmRegistry<'a> + Contains<math::AbsF<'a>> + Contains<math::AcosOp<'a>> + Contains<math::AcoshOp<'a>> + Contains<math::AsinOp<'a>> + Contains<math::AsinhOp<'a>> + Contains<math::Atan2Op<'a>> + Contains<math::AtanOp<'a>> + Contains<math::AtanhOp<'a>> + Contains<math::CbrtOp<'a>> + Contains<math::CeilOp<'a>> + Contains<math::CosOp<'a>> + Contains<math::CoshOp<'a>> + Contains<math::ErfOp<'a>> + Contains<math::ErfcOp<'a>> + Contains<math::ExpOp<'a>> + Contains<math::Exp2Op<'a>> + Contains<math::ExpM1Op<'a>> + Contains<math::FloorOp<'a>> + Contains<math::FmaOp<'a>> + Contains<math::LogOp<'a>> + Contains<math::Log2Op<'a>> + Contains<math::Log10Op<'a>> + Contains<math::Log1pOp<'a>> + Contains<math::PowFOp<'a>> + Contains<math::RoundEvenOp<'a>> + Contains<math::RoundOp<'a>> + Contains<math::SinOp<'a>> + Contains<math::SinhOp<'a>> + Contains<math::SqrtOp<'a>> + Contains<math::RsqrtOp<'a>> + Contains<math::TanOp<'a>> + Contains<math::TanhOp<'a>> + Contains<math::TruncOp<'a>>, X: Executor + Sync> Pass<'a, O, X> for ConvertMathToLibm {
    const NAME: &'static str = "convert-math-to-libm";
    const ANCHOR: Option<&'static str> = Some("builtin.module");

    fn run(ssa: &mut SSA<'a, O>, op: OpId, _: &Options<'_>, _: &X) -> Result<(), mlircontext::Error> {
        let patterns: Selection<'a, O, MathToLibmPatterns<'a>> = Selection::all();
        apply_partial_conversion::<O, _, (), (InDialect<math::MathDialect<'a>>, ())>(ssa, op, &patterns)
    }
}
