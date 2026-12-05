//! mlirpass's side of MLIR 23.1.5's `math` dialect: the folds of its ops (one file each, sharing
//! `_fold.rs` and arith's `Folder`); no canonicalization patterns; its constants are arith's
//! (upstream `MathDialect::materializeConstant` makes `arith.constant`)

use mlircontext::{Contains, Registry};
use mlirformat::math::{AbsF, CeilOp, FloorOp, RoundEvenOp, CopySignOp, AbsIOp, CountLeadingZerosOp, CountTrailingZerosOp, CtPopOp, IPowIOp, RsqrtOp, FPowIOp, SincosOp, IsFiniteOp, IsInfOp, IsNaNOp, IsNormalOp, Atan2Op, PowFOp, SqrtOp, RoundOp, TruncOp, ExpM1Op, AcosOp, AcoshOp, AsinOp, AsinhOp, AtanOp, AtanhOp, CosOp, CoshOp, SinOp, SinhOp, ErfOp, ErfcOp, LogOp, Log2Op, Log10Op, Log1pOp, ExpOp, Exp2Op, TanOp, TanhOp, CbrtOp};

use crate::dialects::arith::ArithConstants;
use crate::rewrite::DialectRewrites;

mod _fold;
mod absf;
mod absi;
mod acos;
mod acosh;
mod asin;
mod asinh;
mod atan;
mod atan2;
mod atanh;
mod cbrt;
mod ceil;
mod copysign;
mod cos;
mod cosh;
mod ctlz;
mod ctpop;
mod cttz;
mod erf;
mod erfc;
mod exp;
mod exp2;
mod expm1;
mod floor;
mod fpowi;
mod ipowi;
mod isfinite;
mod isinf;
mod isnan;
mod isnormal;
mod log;
mod log10;
mod log1p;
mod log2;
mod powf;
mod round;
mod roundeven;
mod rsqrt;
mod sin;
mod sincos;
mod sinh;
mod sqrt;
mod tan;
mod tanh;
mod trunc;

impl<'a, O: Registry + Contains<mlirformat::arith::Constant<'a>> + Contains<AbsF<'a>> + Contains<CeilOp<'a>> + Contains<FloorOp<'a>> + Contains<RoundEvenOp<'a>> + Contains<CopySignOp<'a>> + Contains<AbsIOp<'a>> + Contains<CountLeadingZerosOp<'a>> + Contains<CountTrailingZerosOp<'a>> + Contains<CtPopOp<'a>> + Contains<IPowIOp<'a>> + Contains<RsqrtOp<'a>> + Contains<FPowIOp<'a>> + Contains<SincosOp<'a>> + Contains<IsFiniteOp<'a>> + Contains<IsInfOp<'a>> + Contains<IsNaNOp<'a>> + Contains<IsNormalOp<'a>> + Contains<Atan2Op<'a>> + Contains<PowFOp<'a>> + Contains<SqrtOp<'a>> + Contains<RoundOp<'a>> + Contains<TruncOp<'a>> + Contains<ExpM1Op<'a>> + Contains<AcosOp<'a>> + Contains<AcoshOp<'a>> + Contains<AsinOp<'a>> + Contains<AsinhOp<'a>> + Contains<AtanOp<'a>> + Contains<AtanhOp<'a>> + Contains<CosOp<'a>> + Contains<CoshOp<'a>> + Contains<SinOp<'a>> + Contains<SinhOp<'a>> + Contains<ErfOp<'a>> + Contains<ErfcOp<'a>> + Contains<LogOp<'a>> + Contains<Log2Op<'a>> + Contains<Log10Op<'a>> + Contains<Log1pOp<'a>> + Contains<ExpOp<'a>> + Contains<Exp2Op<'a>> + Contains<TanOp<'a>> + Contains<TanhOp<'a>> + Contains<CbrtOp<'a>>> DialectRewrites<'a, O> for mlirformat::math::MathDialect<'a> {
    type Folds = (AbsF<'a>, (CeilOp<'a>, (FloorOp<'a>, (RoundEvenOp<'a>, (CopySignOp<'a>, (AbsIOp<'a>, (CountLeadingZerosOp<'a>, (CountTrailingZerosOp<'a>, (CtPopOp<'a>, (IPowIOp<'a>, (RsqrtOp<'a>, (FPowIOp<'a>, (SincosOp<'a>, (IsFiniteOp<'a>, (IsInfOp<'a>, (IsNaNOp<'a>, (IsNormalOp<'a>, (Atan2Op<'a>, (PowFOp<'a>, (SqrtOp<'a>, (RoundOp<'a>, (TruncOp<'a>, (ExpM1Op<'a>, (AcosOp<'a>, (AcoshOp<'a>, (AsinOp<'a>, (AsinhOp<'a>, (AtanOp<'a>, (AtanhOp<'a>, (CosOp<'a>, (CoshOp<'a>, (SinOp<'a>, (SinhOp<'a>, (ErfOp<'a>, (ErfcOp<'a>, (LogOp<'a>, (Log2Op<'a>, (Log10Op<'a>, (Log1pOp<'a>, (ExpOp<'a>, (Exp2Op<'a>, (TanOp<'a>, (TanhOp<'a>, (CbrtOp<'a>, ()))))))))))))))))))))))))))))))))))))))))))));
    type Canonicalizations = ();
    type Constants = ArithConstants;

    // upstream's inliner interface of the dialect: its ops may be inlined anywhere

    fn is_legal_to_inline_op(_: &mlircontext::SSA<'a, O>, _: mlircontext::OpId, _: mlircontext::RegionId, _: bool) -> bool {
        true
    }

    fn is_legal_to_inline_region(_: &mlircontext::SSA<'a, O>, _: mlircontext::RegionId, _: mlircontext::RegionId, _: bool) -> bool {
        true
    }
}

// The dialect's ops of mlirpass's interfaces (none listed yet)
mlirpass::interfaces!(mlirformat::math::MathDialect {});
