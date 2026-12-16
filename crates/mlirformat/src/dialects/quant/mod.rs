//! quant 方言（按上游 QuantOps.td 由 td_dialect.py 生成）。量化类型 `!quant.uniform<..>` 的规整打印在 text/cursor.rs。
//! 注册哪些 op 由使用者负责。

#[allow(unused_imports)]
use alloc::string::String;
#[allow(unused_imports)]
use alloc::vec::Vec;

#[allow(unused_imports)]
use mlircontext::{Attribute, RegionId, Ty, Type, ValueId};

#[allow(unused_imports)]
use crate::mlir;

#[mlir::dialect("quant")]
pub struct QuantDialect;

impl QuantDialect {
    /// 注册了本方言全部 op 的方言（`dialect!(Quant)` 转调这里）；`default()` 是空表。
    pub fn all() -> Self {
        use crate::Dialect as _;
        let mut d = Self::default();
        d.register_op::<DequantizeCastOp>();
        d.register_op::<QuantizeCastOp>();
        d.register_op::<StorageCastOp>();
        d
    }
}

mod constraints;
use constraints::{Dcast, IntegerAndQuantizedCombination, Qcast, SameScalarOrTensorShape, Scast, quant_FloatScalarOrTensor, quant_IntegerOrQuantizedScalarOrTensor, quant_QuantizedScalarOrTensor};
mod dcast;
mod qcast;
mod scast;
mod uniform;

pub use dcast::DequantizeCastOp;
pub use uniform::{QuantParams, UniformQuantized};
pub use qcast::QuantizeCastOp;
pub use scast::StorageCastOp;
