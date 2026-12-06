//! mliruno 格式层：MC / Asm / IR 三种模式的解析与打印，以及 `SsaCfg`。

extern crate alloc;

mod asm;
// 方言层特批用 pub mod：路径为 mlirformat::dialects::<方言>::<Op>（SPEC 6.6）
pub mod dialects;
mod error;
mod ir;
mod mc;
mod registry;
mod ssacfg;
mod text;

pub use asm::{Asm, AsmParse, AsmPrint};
pub use error::ParseError;
pub use ir::{IR, IRParse, IRPrint};
pub use mc::{MC, MCParse, MCPrint};
pub use registry::{DialectRegistry, Dialects, OpTable, RegisteredOp};
pub use ssacfg::{At, BlockOps, Def, Mapping, Preorder, Resource, SsaError, Use, SsaCfg};
pub use text::{parse, print, Cursor, Printer};
