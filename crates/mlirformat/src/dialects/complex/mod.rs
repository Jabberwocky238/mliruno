use crate::Attribute;
use crate::Type;
use crate::ValueId;
use crate::mlir;

mod abs;
pub use abs::*;
mod add;
pub use add::*;
mod angle;
pub use angle::*;
mod atan2;
pub use atan2::*;
mod bitcast;
pub use bitcast::*;
mod conj;
pub use conj::*;
mod constant;
pub use constant::*;
mod cos;
pub use cos::*;
mod create;
pub use create::*;
mod div;
pub use div::*;
mod eq;
pub use eq::*;
mod exp;
pub use exp::*;
mod expm1;
pub use expm1::*;
mod im;
pub use im::*;
mod log;
pub use log::*;
mod log1p;
pub use log1p::*;
mod mul;
pub use mul::*;
mod neg;
pub use neg::*;
mod neq;
pub use neq::*;
mod pow;
pub use pow::*;
mod powi;
pub use powi::*;
mod re;
pub use re::*;
mod rsqrt;
pub use rsqrt::*;
mod sign;
pub use sign::*;
mod sin;
pub use sin::*;
mod sqrt;
pub use sqrt::*;
mod sub;
pub use sub::*;
mod tan;
pub use tan::*;
mod tanh;
pub use tanh::*;

#[mlir::dialect(
    "complex",
    ops = [ConjOp, CosOp, ExpOp, Expm1Op, LogOp, Log1pOp, NegOp, RsqrtOp, SignOp, SinOp, SqrtOp, TanOp, TanhOp, ReOp, ImOp, AbsOp, AngleOp, AddOp, SubOp, MulOp, DivOp, PowOp, Atan2Op, EqualOp, NotEqualOp, ConstantOp, CreateOp, BitcastOp, PowiOp],
    dependents = ["arith"],
    materializer
)]
pub struct ComplexDialect;
