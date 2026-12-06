//! mliruno 格式层：MC / Asm / IR 三种模式的解析与打印，以及 `SSACFG`。

extern crate alloc;

mod asm;
mod dialects;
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
pub use registry::{DialectRegistry, OpTable, RegisteredOp};
pub use ssacfg::{At, BlockOps, Def, Mapping, OperationState, Preorder, Resource, SsaError, Use, SSACFG};
pub use text::{parse, print};
