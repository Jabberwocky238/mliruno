//! func 方言（自旧 mliruno 搬入，op 由 `#[mlir::op]` 生成）。注册哪些 op 由使用者负责。

#[allow(unused_imports)]
use mlircontext::{Attribute, Context, FunctionType, IntoStatic, NamedAttr, RegionId, Signature, Type, ValueId};

#[allow(unused_imports)]
use crate::function::{parse_args, parse_results, per_value, print_args, print_results};
#[allow(unused_imports)]
use crate::{mlir, named, symbol_name, symbol_text, Cursor, IRParse, IRPrint, ParseError, Printer, SsaCfg};

#[mlir::dialect("func")]
pub struct FuncDialect;

mod call;
mod call_indirect;
mod constant;
mod func_op;
mod return_;

pub use call::Call;
pub use call_indirect::CallIndirect;
pub use constant::Constant;
pub use func_op::FuncOp;
pub use return_::Return;
