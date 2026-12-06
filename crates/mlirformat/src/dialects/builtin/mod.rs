//! builtin 方言（自旧 mliruno 搬入，op 由 `#[mlir::op]` 生成）。注册哪些 op 由使用者负责。

#[allow(unused_imports)]
use mlircontext::{Attribute, Context, IntoStatic, RegionId, Type, ValueId};

#[allow(unused_imports)]
use crate::{mlir, named, symbol_name, symbol_text, Cursor, IRParse, IRPrint, ParseError, Printer, SsaCfg};

#[mlir::dialect("builtin", aliases = [("affine_map<", "map"), ("affine_set<", "set"), ("loc(", "loc")])]
pub struct BuiltinDialect;

impl BuiltinDialect {
    /// 注册了本方言全部 op 的方言（`dialect!(Builtin)` 转调这里）；`default()` 是空表。
    pub fn all() -> Self {
        use crate::Dialect as _;
        let mut d = Self::default();
        d.register_op::<ModuleOp>();
        d.register_op::<UnrealizedConversionCast>();
        d
    }
}

mod module;
mod unrealized_conversion_cast;

pub use module::ModuleOp;
pub use unrealized_conversion_cast::UnrealizedConversionCast;
