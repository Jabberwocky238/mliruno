//! index 方言：`index` 类型上的整数运算（位宽由目标决定）。注册哪些 op 由使用者负责：
//! `IndexDialect::default()` 后逐个 `register_op`。

use mlircontext::{Attribute, Type, ValueId};

use crate::{mlir, SsaCfg};

#[mlir::dialect("index")]
pub struct IndexDialect;

/// `index.cmp` 的谓词（`#index<cmp_predicate slt>`）
#[derive(Debug, Clone, Copy, PartialEq, Eq, mlir::Cases)]
#[allow(non_camel_case_types)]
pub enum IndexCmpPredicate {
    eq = 0,
    ne = 1,
    slt = 2,
    sle = 3,
    sgt = 4,
    sge = 5,
    ult = 6,
    ule = 7,
    ugt = 8,
    uge = 9,
}

mod add;
mod r#and;
mod bool_constant;
mod casts;
mod castu;
mod ceildivs;
mod ceildivu;
mod cmp;
mod constant;
mod divs;
mod divu;
mod floordivs;
mod maxs;
mod maxu;
mod mins;
mod minu;
mod mul;
mod r#or;
mod rems;
mod remu;
mod shl;
mod shrs;
mod shru;
mod sizeof;
mod sub;
mod xor;

pub use add::AddOp;
pub use r#and::AndOp;
pub use bool_constant::BoolConstantOp;
pub use casts::CastSOp;
pub use castu::CastUOp;
pub use ceildivs::CeilDivSOp;
pub use ceildivu::CeilDivUOp;
pub use cmp::CmpOp;
pub use constant::ConstantOp;
pub use divs::DivSOp;
pub use divu::DivUOp;
pub use floordivs::FloorDivSOp;
pub use maxs::MaxSOp;
pub use maxu::MaxUOp;
pub use mins::MinSOp;
pub use minu::MinUOp;
pub use mul::MulOp;
pub use r#or::OrOp;
pub use rems::RemSOp;
pub use remu::RemUOp;
pub use shl::ShlOp;
pub use shrs::ShrSOp;
pub use shru::ShrUOp;
pub use sizeof::SizeOfOp;
pub use sub::SubOp;
pub use xor::XOrOp;
