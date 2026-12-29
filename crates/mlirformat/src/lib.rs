//! mliruno 格式层：MC / Asm / IR 三种模式的解析与打印，以及 `SsaCfg`。
// `Constraint::check` 声明返回 `Result<(), impl Into<VerifyMsg>>`，各实现写具体的 `Result<(), String>` 或 `Result<(), VerifyMsg>`
#![allow(refining_impl_trait)]

extern crate alloc;
// 宏生成的代码写 `::mliruno::format::..` / `::mliruno::context::..`（使用方只依赖 mliruno）；
// 本 crate 内的方言与测试也走同一路径：`mliruno` 指本 crate，`format`、`context` 是根上的私有别名（不导出）
// 宏生成的代码写 `::mlirformat::..`：本 crate 里也按这个名字解析
extern crate self as mlirformat;

mod asm;
mod constant_like;
mod constraint;
// 方言层特批用 pub mod：路径为 mlirformat::dialects::<方言>::<Op>（SPEC 6.6）
pub mod dialects;
// 便利宏 dialect!(Scf)（#[macro_export]，路径 mlirformat::dialect!）
mod dialect_macro;
mod error;
mod fixup;
mod flow;
mod function;
mod generated;
mod ir;
mod mem_access;
mod location;
mod machine;
mod mc;
mod fastmath;
mod prop;
mod registry;
mod sdm_table;
mod shaped;
mod lazy;
mod ssacfg;
mod struct_params;
mod symbol;
mod table;
mod text;

// 宏的冒烟测试放在 crate 内：生成代码的 `::mliruno::format` 路径只在本 crate（或依赖 mliruno 的使用方）里可解析
#[cfg(all(test, feature = "dialect-aarch64", feature = "dialect-riscv"))]
mod test_macro;

pub use asm::{Asm, AsmCursor, AsmParse, AsmPrint, AsmPrinter};
pub use constant_like::{ConstQuery, ConstantLike};
pub use constraint::*;
pub use error::{ParseError, PrintError};
pub use fastmath::FastMathFlags;
pub use fixup::{Fixup, FixupKind, Fixups, McOut, Target};
pub use ir::{ArgNamesFn, IRParse, IRPrint, IRVerify, PrintFn, PropsFn, ResultNamesFn, ShadowArgsFn, VerifyFn};
pub use mem_access::{Access, AccessKind, AccessResource, AccessSize, MemAccess, MemAccessFn, MemItem};
pub use location::Location;
pub use mlirformat_macros as mlir;
// 宏（mlirformat-macros）生成的代码要用的 mlircontext 的项，经本 crate 二次导出：生成代码只写 `::mlirformat::..`，
// 不直接写 `::mlircontext` / `::mliruno`（用户 12-16）。只列宏实际用到的
#[doc(hidden)]
pub use mlircontext::{AffineBin, AffineExpr, AffineMap, AffineSet, Attribute, BlockId, Context, Interners, IntoStatic, NamedAttr, Op, OpId, Operation, OperationState, Part, RegionId, Slot, SlotArity, Str, Traits, Ty, Type, ValueId};
#[doc(hidden)]
pub use generated::{OperandField, attr_field, attr_slot, field_groups, flag_field, group_slot};
pub use prop::{Cases, OverflowFlags, PropValue};
pub use machine::{AsmValue, ImpliesReg, McBits, PairOff, RShift, Reg, UImm};
pub use mc::{McCursor, MC, MCParse, MCPrint};
pub use registry::{AsmFns, Dialect, Dialects, GenericFn, IrFns, McFns, McPrefixes, OpRecord, OpTable, OpUNO};
#[doc(hidden)]
pub use sdm_table::SdmSrc;
#[doc(hidden)]
pub use shaped::Shaped;
pub use struct_params::StructParams;
pub use ssacfg::{At, BlockOps, BlockRef, Def, LendPlan, Mapping, OpRef, Preorder, RegionRef, Resource, SsaCfg, SsaError, SymbolOp, SymbolTable, SymbolTables, Use, ValueRef};
pub use symbol::{Linkage, Symbol, SymbolVisibility};
pub use table::{Entry, Table, Typed};
pub use text::{Cursor, PrintFlags, Printer, parse_attr, parse_type};

/// 测试统一用多线程执行器，线程数取全局默认（工作区 .cargo/config.toml 的 FUNCTABLE_THREADS）
#[cfg(test)]
fn test_exec() -> functable::MultiThreadExecutor {
    functable::MultiThreadExecutor::default()
}
