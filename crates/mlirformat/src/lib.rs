//! mliruno 格式层：MC / Asm / IR 三种模式的解析与打印，以及 `SsaCfg`。

extern crate alloc;
// 宏生成的代码写 `::mlirformat::..`，本 crate 内的方言也用同一路径
extern crate self as mlirformat;

mod asm;
// 方言层特批用 pub mod：路径为 mlirformat::dialects::<方言>::<Op>（SPEC 6.6）
pub mod dialects;
// 便利宏 dialect!(Scf)（#[macro_export]，路径 mlirformat::dialect!）
mod dialect_macro;
mod error;
mod exec;
mod fixup;
mod flow;
mod function;
mod ir;
mod machine;
mod mc;
mod prop;
mod registry;
mod ssacfg;
mod text;

pub use asm::{parse_asm, print_asm, Asm, AsmCursor, AsmParse, AsmPrint, AsmPrinter};
pub use error::{ParseError, PrintError};
pub use exec::{Exec, Task};
pub use fixup::{Fixup, FixupKind, Fixups, McOut, Target};
pub use ir::{IR, IRParse, IRPrint};
pub use mlirformat_macros as mlir;
pub use prop::{attr_type, element_type, fixed_type, i1_like, join_types, named, op_prop, parse_index_list, parse_index_list_in, print_index_list, print_index_list_in, props_dict, segment_sizes, split_groups, symbol_name, symbol_text, tensor_result, Cases, PropSpec, PropValue};
pub use machine::{AsmValue, McBits, Reg, UImm};
pub use mc::{parse_mc, print_mc, McCursor, MC, MCParse, MCPrint};
pub use registry::{Dialect, Dialects, OpTable, AsmUNO, McUNO, OpUNO};
pub use ssacfg::{At, BlockOps, Def, Mapping, Preorder, Resource, SsaError, Use, SsaCfg};
pub use text::{parse, print, Cursor, Printer};
