//! complex 方言。注册哪些 op 由使用者负责：`ComplexDialect::default()` 后逐个 `register_op`。

#[allow(unused_imports)]
use mlircontext::{Attribute, IntoStatic, Ty, Type, ValueId};

use crate::mlir;
#[allow(unused_imports)]
use constraints::{ComplexBitcast, ComplexConstant};

#[mlir::dialect("complex")]
pub struct ComplexDialect;

impl ComplexDialect {
    /// 注册了本方言全部 op 的方言（`dialect!(Complex)` 转调这里）；`default()` 是空表。
    pub fn all() -> Self {
        use crate::Dialect as _;
        let mut d = Self::default();
        d.register_op::<AbsOp>();
        d.register_op::<AddOp>();
        d.register_op::<AngleOp>();
        d.register_op::<Atan2Op>();
        d.register_op::<BitcastOp>();
        d.register_op::<ConjOp>();
        d.register_op::<ConstantOp>();
        d.register_op::<CosOp>();
        d.register_op::<CreateOp>();
        d.register_op::<DivOp>();
        d.register_op::<EqualOp>();
        d.register_op::<ExpOp>();
        d.register_op::<Expm1Op>();
        d.register_op::<ImOp>();
        d.register_op::<LogOp>();
        d.register_op::<Log1pOp>();
        d.register_op::<MulOp>();
        d.register_op::<NegOp>();
        d.register_op::<NotEqualOp>();
        d.register_op::<PowOp>();
        d.register_op::<PowiOp>();
        d.register_op::<ReOp>();
        d.register_op::<RsqrtOp>();
        d.register_op::<SignOp>();
        d.register_op::<SinOp>();
        d.register_op::<SqrtOp>();
        d.register_op::<SubOp>();
        d.register_op::<TanOp>();
        d.register_op::<TanhOp>();
        d
    }
}

/// `complex<T>` 的实部、虚部类型 `T`（MLIR 的 `ComplexType::getElementType`）；不是复数类型时为它本身
fn part_type(t: &Type<'_>) -> Type<'static> {
    match t {
        Type::Complex(e) => (**e).clone().into_static(),
        t => t.clone().into_static(),
    }
}

mod constraints;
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

#[cfg(test)]
mod test_verify;
