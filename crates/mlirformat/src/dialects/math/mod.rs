//! math 方言（自旧 mliruno 搬入，op 由 `#[mlir::op]` 生成）。注册哪些 op 由使用者负责：
//! `MathDialect::default()` 后逐个 `register_op`。

#[allow(unused_imports)]
use mlircontext::{Attribute, Context, IntoStatic, Type, ValueId};

#[allow(unused_imports)]
use crate::{mlir, Cursor, IRParse, IRPrint, ParseError, Printer, SsaCfg};

#[mlir::dialect("math")]
pub struct MathDialect;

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
