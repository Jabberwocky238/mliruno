//! mliruno 格式层：MC / Asm / IR 三种模式的解析与打印，以及 `StaticSingleAssignment`。
// `Constraint::check` 声明返回 `Result<(), impl Into<VerifyMsg>>`，各实现写具体的 `Result<(), String>` 或 `Result<(), VerifyMsg>`
#![allow(refining_impl_trait)]

extern crate alloc;
// 宏生成的代码写 `::mliruno::format::..` / `::mliruno::context::..`（使用方只依赖 mliruno）；
// 本 crate 内的方言与测试也走同一路径：`mliruno` 指本 crate，`format`、`context` 是根上的私有别名（不导出）
// 宏生成的代码写 `::mlirformat::..`：本 crate 里也按这个名字解析
extern crate self as mlirformat;

// 照搬上游算法的地方多，按下标循环、与运算符同名的方法都是有意的
#[allow(clippy::should_implement_trait, clippy::needless_range_loop, clippy::result_unit_err)]
mod affine;
mod asm;
mod body;
mod constant;
mod cursor;
// 方言层特批用 pub mod：路径为 mlirformat::dialects::<方言>::<Op>（SPEC 6.6）
pub mod dialects;
mod error;
mod ir;
mod location;
mod machine;
mod mc;
#[allow(clippy::should_implement_trait, clippy::needless_range_loop)]
mod num;
mod printer;
mod prop;
mod registry;
mod scan;
mod shaped;
mod symbol;
mod traits;
mod verifys;
mod write;

// 宏的冒烟测试放在 crate 内：生成代码的 `::mliruno::format` 路径只在本 crate（或依赖 mliruno 的使用方）里可解析
#[cfg(all(test, feature = "dialect-aarch64", feature = "dialect-riscv"))]
mod test_macro;

pub use affine::{AffineBin, AffineExpr, AffineMap, AffineSet, StridedLayout};
pub use asm::{Asm, AsmCursor, AsmParse, AsmPrint, AsmPrinter, AsmValue};
pub use body::{Body, FastMathFlags, StructParams};
pub use constant::{Const, Scalar};
pub use constant::{ConstQuery, ConstantLike};
pub use cursor::{Cursor, parse_attr, parse_type};
pub use error::{ParseError, PrintError};
pub use machine::{ABI, AbiArgs, AbiCall, AbiClass, AbiLoc, ImmIn, ImpliesReg, PairOff, RShift, Reg, UImm};
#[doc(hidden)]
pub use machine::SdmSrc;
pub use mc::{Fixup, FixupKind, Fixups, McOut, Target};
pub use ir::{ArgNamesFn, IRParse, IRPrint, IRVerify, PrintFn, PropsFn, ResultNamesFn, ShadowArgsFn, VerifyFn};
pub use location::Location;
pub use mlirformat_macros as mlir;
// 宏（mlirformat-macros）生成的代码要用的 mlircontext 的项，经本 crate 二次导出：生成代码只写 `::mlirformat::..`，
// 不直接写 `::mlircontext` / `::mliruno`（用户 12-16）。只列宏实际用到的
#[doc(hidden)]
pub use mlircontext::{Attr, AttrData, BlockId, Context, Interners, Op, OpId, Operation, Part, RegionId, Slot, SlotArity, StaticSingleAssignment, Sym, Traits, Ty, ValueId};
#[doc(hidden)]
pub use prop::{OperandField, attr_field, attr_slot, field_groups, flag_field, group_slot};
pub use printer::{PrintFlags, Printer};
pub use prop::{Cases, OverflowFlags, PropValue};
pub use mc::{MC, MCParse, MCPrint, McBits, McCursor};
pub use num::{ApFloat, ApInt, WideFloat};
pub use registry::{AsmFns, Dialect, Dialects, GenericFn, IrFns, McFns, McPrefixes, OpRecord, OpTable, OpUNO};
#[doc(hidden)]
pub use shaped::Shaped;
pub use symbol::{Linkage, Symbol, SymbolOp, SymbolTable, SymbolTables, SymbolVisibility};
pub use registry::{Entry, Table, Typed};
pub use traits::*;
pub use verifys::*;

/// 测试统一用多线程执行器，线程数取全局默认（工作区 .cargo/config.toml 的 FUNCTABLE_THREADS）
#[cfg(test)]
fn test_exec() -> functable::MultiThreadExecutor {
    functable::MultiThreadExecutor::default()
}
