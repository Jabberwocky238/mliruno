//! ub 方言：未定义行为。`ub.poison` 是可随意取值的常量（折叠时可任选其值），
//! `ub.unreachable` 标出执行不到的位置。注册哪些 op 由使用者负责：`UbDialect::default()` 后逐个 `register_op`。

use mlircontext::Ty;

use crate::mlir;

mod attrs;
pub use attrs::PoisonAttr;

#[mlir::dialect(
    "ub",
    attrs(PoisonAttr)
)]
pub struct UbDialect;

impl UbDialect {
    /// 注册了本方言全部 op 的方言（`dialect!(Ub)` 转调这里）；`default()` 是空表。
    pub fn all() -> Self {
        use crate::Dialect as _;
        let mut d = Self::default();
        d.register_op::<PoisonOp>();
        d.register_op::<UnreachableOp>();
        d
    }
}

mod poison;
mod unreachable;

pub use poison::PoisonOp;
pub use unreachable::UnreachableOp;
