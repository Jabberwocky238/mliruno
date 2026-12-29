//! func 方言（自旧 mliruno 搬入，op 由 `#[mlir::op]` 生成）。注册哪些 op 由使用者负责。

#[allow(unused_imports)]
use mlircontext::{Context, RegionId, StaticSingleAssignment, Ty, ValueId};

#[allow(unused_imports)]
use crate::ir::Args;
#[allow(unused_imports)]
use crate::{Cursor, IRParse, IRPrint, mlir, ParseError, Printer};

#[mlir::dialect("func")]
pub struct FuncDialect;

impl FuncDialect {
    /// 注册了本方言全部 op 的方言（`dialect!(Func)` 转调这里）；`default()` 是空表。
    pub fn all() -> Self {
        use crate::Dialect as _;
        let mut d = Self::default();
        d.register_op::<Call>();
        d.register_op::<CallIndirect>();
        d.register_op::<Constant>();
        d.register_op::<FuncOp>();
        d.register_op::<Return>();
        d
    }
}

mod call;
mod call_indirect;
mod constant;
mod func_op;
mod return_;
#[cfg(test)]
mod test_verify;

pub use call::Call;
#[allow(unused_imports)]
use crate::traits::CalleeTypes;
use crate::verifys::{EntryMatchesSignature, FuncReturnMatchesFunc};
pub use call_indirect::CallIndirect;
pub use constant::Constant;
pub use func_op::FuncOp;
pub use return_::Return;
