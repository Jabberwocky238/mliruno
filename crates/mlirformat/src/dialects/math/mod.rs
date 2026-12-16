//! math 方言（自旧 mliruno 搬入，op 由 `#[mlir::op]` 生成）。注册哪些 op 由使用者负责：
//! `MathDialect::default()` 后逐个 `register_op`。

#[allow(unused_imports)]
use mlircontext::{Attribute, Context, IntoStatic, Ty, Type, ValueId};

#[allow(unused_imports)]
use crate::{mlir, Cursor, IRParse, IRPrint, ParseError, Printer, SsaCfg};

#[mlir::dialect("math")]
pub struct MathDialect;

impl MathDialect {
    /// 注册了本方言全部 op 的方言（`dialect!(Math)` 转调这里）；`default()` 是空表。
    pub fn all() -> Self {
        use crate::Dialect as _;
        let mut d = Self::default();
        d.register_op::<AbsF>();
        d.register_op::<AbsIOp>();
        d.register_op::<AcosOp>();
        d.register_op::<AcoshOp>();
        d.register_op::<AsinOp>();
        d.register_op::<AsinhOp>();
        d.register_op::<AtanOp>();
        d.register_op::<Atan2Op>();
        d.register_op::<AtanhOp>();
        d.register_op::<CbrtOp>();
        d.register_op::<CeilOp>();
        d.register_op::<ClampFOp>();
        d.register_op::<CopySignOp>();
        d.register_op::<CosOp>();
        d.register_op::<CoshOp>();
        d.register_op::<CountLeadingZerosOp>();
        d.register_op::<CtPopOp>();
        d.register_op::<CountTrailingZerosOp>();
        d.register_op::<ErfOp>();
        d.register_op::<ErfcOp>();
        d.register_op::<ExpOp>();
        d.register_op::<Exp2Op>();
        d.register_op::<ExpM1Op>();
        d.register_op::<FloorOp>();
        d.register_op::<FmaOp>();
        d.register_op::<FPowIOp>();
        d.register_op::<IPowIOp>();
        d.register_op::<IsFiniteOp>();
        d.register_op::<IsInfOp>();
        d.register_op::<IsNaNOp>();
        d.register_op::<IsNormalOp>();
        d.register_op::<LogOp>();
        d.register_op::<Log10Op>();
        d.register_op::<Log1pOp>();
        d.register_op::<Log2Op>();
        d.register_op::<PowFOp>();
        d.register_op::<RoundOp>();
        d.register_op::<RoundEvenOp>();
        d.register_op::<RsqrtOp>();
        d.register_op::<SinOp>();
        d.register_op::<SincosOp>();
        d.register_op::<SinhOp>();
        d.register_op::<SqrtOp>();
        d.register_op::<TanOp>();
        d.register_op::<TanhOp>();
        d.register_op::<TruncOp>();
        d
    }
}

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
mod clampf;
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
mod fma;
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

pub use absf::AbsF;
pub use absi::AbsIOp;
pub use acos::AcosOp;
pub use acosh::AcoshOp;
pub use asin::AsinOp;
pub use asinh::AsinhOp;
pub use atan::AtanOp;
pub use atan2::Atan2Op;
pub use atanh::AtanhOp;
pub use cbrt::CbrtOp;
pub use ceil::CeilOp;
pub use clampf::ClampFOp;
pub use copysign::CopySignOp;
pub use cos::CosOp;
pub use cosh::CoshOp;
pub use ctlz::CountLeadingZerosOp;
pub use ctpop::CtPopOp;
pub use cttz::CountTrailingZerosOp;
pub use erf::ErfOp;
pub use erfc::ErfcOp;
pub use exp::ExpOp;
pub use exp2::Exp2Op;
pub use expm1::ExpM1Op;
pub use floor::FloorOp;
pub use fma::FmaOp;
pub use fpowi::FPowIOp;
pub use ipowi::IPowIOp;
pub use isfinite::IsFiniteOp;
pub use isinf::IsInfOp;
pub use isnan::IsNaNOp;
pub use isnormal::IsNormalOp;
pub use log::LogOp;
pub use log10::Log10Op;
pub use log1p::Log1pOp;
pub use log2::Log2Op;
pub use powf::PowFOp;
pub use round::RoundOp;
pub use roundeven::RoundEvenOp;
pub use rsqrt::RsqrtOp;
pub use sin::SinOp;
pub use sincos::SincosOp;
pub use sinh::SinhOp;
pub use sqrt::SqrtOp;
pub use tan::TanOp;
pub use tanh::TanhOp;
pub use trunc::TruncOp;
