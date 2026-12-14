//! cf 方言（自旧 mliruno 搬入，op 由 `#[mlir::op]` 生成）。注册哪些 op 由使用者负责：
//! `CfDialect::default()` 后逐个 `register_op`。

#[allow(unused_imports)]
use mlircontext::{Attribute, BlockId, Context, IntoStatic, Type, ValueId};

#[allow(unused_imports)]
use crate::{mlir, Cursor, IRParse, IRPrint, ParseError, Printer, SsaCfg};
#[allow(unused_imports)]
use crate::{BranchWeights, SuccessorOperands};

#[mlir::dialect("cf")]
pub struct CfDialect;

impl CfDialect {
    /// 注册了本方言全部 op 的方言（`dialect!(Cf)` 转调这里）；`default()` 是空表。
    pub fn all() -> Self {
        use crate::Dialect as _;
        let mut d = Self::default();
        d.register_op::<Assert>();
        d.register_op::<Br>();
        d.register_op::<CondBr>();
        d.register_op::<Switch>();
        d
    }
}

mod assert;
mod br;
mod cond_br;
mod switch;

pub use assert::Assert;
pub use br::Br;
pub use cond_br::CondBr;
pub use switch::Switch;

#[cfg(test)]
mod test_dialect;
#[cfg(test)]
mod test_verify;
