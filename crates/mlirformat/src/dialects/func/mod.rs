//! func 方言（自旧 mliruno 搬入，op 由 `#[mlir::op]` 生成）。注册哪些 op 由使用者负责。

#[allow(unused_imports)]
use mlircontext::{Attribute, Context, FunctionType, IntoStatic, NamedAttr, RegionId, Signature, Ty, Type, ValueId};

#[allow(unused_imports)]
use crate::function::{parse_args, parse_results, per_value, print_args, print_results};
#[allow(unused_imports)]
use crate::{mlir, Cursor, IRParse, IRPrint, ParseError, Printer, SsaCfg};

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
mod constraints;
mod constant;
mod func_op;
mod return_;
#[cfg(test)]
mod test_verify;

pub use call::Call;
#[allow(unused_imports)]
use constraints::{CalleeTypes, EntryMatchesSignature, ReturnMatchesFunc};
pub use call_indirect::CallIndirect;
pub use constant::Constant;
pub use func_op::FuncOp;
pub use return_::Return;
