//! cf 方言（自旧 mliruno 搬入，op 由 `#[mlir::op]` 生成）。注册哪些 op 由使用者负责：
//! `CfDialect::default()` 后逐个 `register_op`。

#[allow(unused_imports)]
use mlircontext::{Attribute, BlockId, Context, IntoStatic, Type, ValueId};

#[allow(unused_imports)]
use crate::{mlir, Cursor, IRParse, IRPrint, ParseError, Printer, SsaCfg};

#[mlir::dialect("cf")]
pub struct CfDialect;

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
