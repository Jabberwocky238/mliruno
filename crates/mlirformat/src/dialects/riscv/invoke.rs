//! `riscv.invoke`：可能展开的调用（终结 op，同 `aarch64.invoke`）：`call <symbol>`（`auipc` + `jalr`）或 `jalr ra, 0(<rs1>)`，
//! 正常返回落到布局上的下一块（`dest`，须紧接在后），展开时由展开器跳到落地块（`unwind`，见 [`LandingPad`](super::LandingPad)）。
//!
//! - 是调用也是终结 op：调用之后、跳转之前没有别的指令。
//! - 写 ra 与隐式写（返回值所在的物理寄存器，总含 a0 / a1：展开到落地块时那里是异常指针 / 选择子）；隐式读调用参数所在的物理寄存器。
//! - operand 分组：函数指针（0 或 1 个）、隐式读、`dest` 的块参数、`unwind` 的块参数。
//! - 机器码同 `riscv.call` / `riscv.jalr`（这里直接用它们的编码）；反汇编读成它们（这里不登记匹配）。
//! - IR 文字：` @foo implicit(%a : !riscv.x<10>) to ^bb1 unwind ^bb2 : -> !riscv.x<1>, !riscv.x<10>, !riscv.x<11>`；
//!   间接调用为 ` %f implicit(..) to .. unwind .. : <%f 的类型> -> ..`；块参数写作 `^bb1(%x : t)`（同 aarch64 的跳转）

use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{BlockId, Context, StaticSingleAssignment, ValueId};

use super::reg::{AnyReg, Gpr, Ra};
use super::symbol::Symbol;
use super::{Call, Jalr};
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McCursor, McOut, MCParse, MCPrint, mlir, ParseError, PrintError};

/// 可能展开的调用
#[mlir::op(
    "riscv.invoke",
    format = "($rn^):($callee)? (`implicit` `(` $implicit_uses^ `:` type($implicit_uses) `)`)? `to` $dest (`(` $dest_args^ `:` type($dest_args) `)`)? `unwind` $unwind (`(` $unwind_args^ `:` type($unwind_args) `)`)? attr-dict `:` (type($rn)^)? `->` type($ra) (`,` type($implicit_defs)^)?",
    traits(IsTerminator),
    asm_names = super::common::unnamed
)]
#[derive(PartialEq)]
pub struct Invoke {
    /// 被调函数（`rn` 为 `None` 时）
    pub callee: Symbol,
    /// 经寄存器调用（`blr`）时的函数指针
    pub rn: Option<ValueId>,
    /// 隐式读（调用参数所在的物理寄存器）
    pub implicit_uses: Vec<ValueId>,
    /// 返回地址：固定写 ra
    #[dtype]
    pub ra: Ra,
    /// 隐式写（返回值所在的物理寄存器）
    #[dtype]
    pub implicit_defs: Vec<AnyReg>,
    /// 正常返回（布局上的下一块）
    pub dest: BlockId,
    pub dest_args: Vec<ValueId>,
    /// 落地块
    pub unwind: BlockId,
    pub unwind_args: Vec<ValueId>,
}

/// 同样编码的普通调用（`riscv.call` / `riscv.jalr`）
fn as_call(i: &Invoke) -> Result<Call, Jalr> {
    match i.rn {
        None => Ok(Call { target: i.callee.clone(), implicit_uses: i.implicit_uses.clone(), implicit_defs: i.implicit_defs.clone(), ..Call::default() }),
        Some(rs1) => Err(Jalr { rs1, rd: Gpr::RA, implicit_uses: i.implicit_uses.clone(), implicit_defs: i.implicit_defs.clone(), ..Jalr::default() }),
    }
}

impl<'a> AsmParse<'a> for Invoke {
    /// 汇编里读成 `call` / `jalr`
    const MNEMONICS: &'static [&'static str] = &[];

    fn asm_parse(_ctx: &Context, _ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        p.err("riscv.invoke 不从汇编读")
    }
}

impl AsmPrint for Invoke {
    fn asm_print(&self, ctx: &Context, ssa: &StaticSingleAssignment<'_>, p: &AsmPrinter) -> Result<String, PrintError> {
        match as_call(self) {
            Ok(c) => c.asm_print(ctx, ssa, p),
            Err(j) => j.asm_print(ctx, ssa, p),
        }
    }
}

impl<'a> MCParse<'a> for Invoke {
    /// 机器码读成 `call` / `jalr`
    const MATCH: &'static [(u64, u64)] = &[];

    fn mc_parse(_ctx: &Context, _ssa: &mut StaticSingleAssignment<'_>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        p.err("riscv.invoke 不从机器码读")
    }
}

impl MCPrint for Invoke {
    fn mc_print(&self, ctx: &Context, ssa: &StaticSingleAssignment<'_>, out: &mut McOut) -> Result<(), PrintError> {
        match as_call(self) {
            Ok(c) => c.mc_print(ctx, ssa, out)?,
            Err(j) => j.mc_print(ctx, ssa, out)?,
        }
        out.falls_to(self.dest);
        Ok(())
    }
}
