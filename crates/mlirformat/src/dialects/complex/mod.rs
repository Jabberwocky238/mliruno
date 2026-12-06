//! complex 方言。注册哪些 op 由使用者负责：`ComplexDialect::default()` 后逐个 `register_op`。

#[allow(unused_imports)]
use mlircontext::{Attribute, IntoStatic, Type, ValueId};

use crate::mlir;

#[mlir::dialect("complex")]
pub struct ComplexDialect;

/// `complex<T>` 的实部、虚部类型 `T`（MLIR 的 `ComplexType::getElementType`）；不是复数类型时为它本身
fn part_type(t: &Type<'_>) -> Type<'static> {
    match t {
        Type::Complex(e) => (**e).clone().into_static(),
        t => t.clone().into_static(),
    }
}

mod abs;
mod add;
mod angle;
mod atan2;
mod bitcast;
mod conj;
mod constant;
mod cos;
mod create;
mod div;
mod eq;
mod exp;
mod expm1;
mod im;
mod log;
mod log1p;
mod mul;
mod neg;
mod neq;
mod pow;
mod powi;
mod re;
mod rsqrt;
mod sign;
mod sin;
mod sqrt;
mod sub;
mod tan;
mod tanh;

pub use abs::AbsOp;
pub use add::AddOp;
pub use angle::AngleOp;
pub use atan2::Atan2Op;
pub use bitcast::BitcastOp;
pub use conj::ConjOp;
pub use constant::ConstantOp;
pub use cos::CosOp;
pub use create::CreateOp;
pub use div::DivOp;
pub use eq::EqualOp;
pub use exp::ExpOp;
pub use expm1::Expm1Op;
pub use im::ImOp;
pub use log::LogOp;
pub use log1p::Log1pOp;
pub use mul::MulOp;
pub use neg::NegOp;
pub use neq::NotEqualOp;
pub use pow::PowOp;
pub use powi::PowiOp;
pub use re::ReOp;
pub use rsqrt::RsqrtOp;
pub use sign::SignOp;
pub use sin::SinOp;
pub use sqrt::SqrtOp;
pub use sub::SubOp;
pub use tan::TanOp;
pub use tanh::TanhOp;
