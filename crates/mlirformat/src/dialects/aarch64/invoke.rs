//! `aarch64.invoke`：可能展开的调用（终结 op，同 LLVM 的 `invoke` / Cranelift 的 `try_call`）：`bl <symbol>` 或
//! `blr <Xn>`，正常返回落到布局上的下一块（`dest`，须紧接在后），展开时由展开器跳到落地块（`unwind`，见
//! [`LandingPad`](super::LandingPad)）。
//!
//! - 是调用也是终结 op：调用之后、跳转之前没有别的指令，分配器的搬运不会落在两者之间（展开器从调用返回点直接到落地块）。
//! - 写 x30 与隐式写（返回值所在的物理寄存器）；隐式读调用参数所在的物理寄存器。
//! - operand 分组：函数指针（0 或 1 个）、隐式读、`dest` 的块参数、`unwind` 的块参数。
//! - 机器码同 `bl` / `blr`；这里直接用它们的编码；反汇编读成它们（不登记匹配）。目标文件的调用点表（`.gcc_except_table`）取这条指令的范围
//!   与落地块的偏移。
//! - IR 文字：` @foo implicit(%a : !aarch64.x<0>) to ^bb1 unwind ^bb2 : -> !aarch64.x<30>, !aarch64.x<0>`；
//!   间接调用为 ` %f implicit(..) to .. unwind .. : <%f 的类型> -> ..`；块参数写作 `^bb1(%x : t)`

use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{BlockId, Context, StaticSingleAssignment, ValueId};

use super::reg::{DataReg, Lr};
use super::symbol::{PcRel, Symbol};
use super::{Bl, Blr};
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McCursor, McOut, MCParse, MCPrint, mlir, ParseError, PrintError, PhysRegs};

/// 可能展开的调用
#[mlir::op(
    "aarch64.invoke",
    format = "($rn^):($callee)? (`implicit` `(` $implicit_uses^ `:` type($implicit_uses) `)`)? `to` $dest (`(` $dest_args^ `:` type($dest_args) `)`)? `unwind` $unwind (`(` $unwind_args^ `:` type($unwind_args) `)`)? attr-dict `:` (type($rn)^)? `->` type($lr) (`,` type($implicit_defs)^)?",
    traits(IsTerminator, ReadsAny, WritesAny, VolatileWrite, PhysRegs(implicit_defs))
)]
#[derive(PartialEq)]
pub struct Invoke {
    /// 被调函数（`rn` 为 `None` 时）
    #[attr]
    pub callee: Symbol,
    /// 经寄存器调用（`blr`）时的函数指针
    pub rn: Option<ValueId>,
    /// 隐式读（调用参数所在的物理寄存器）
    pub implicit_uses: Vec<ValueId>,
    /// 返回地址：固定写 x30
    #[dtype]
    pub lr: Lr,
    /// 隐式写（返回值所在的物理寄存器）
    #[dtype]
    pub implicit_defs: Vec<DataReg>,
    /// 正常返回（布局上的下一块）
    pub dest: BlockId,
    pub dest_args: Vec<ValueId>,
    /// 落地块
    pub unwind: BlockId,
    pub unwind_args: Vec<ValueId>,
}

/// 同样编码的普通调用（`bl` / `blr`；隐式读写不进编码，不带）
fn as_call(i: &Invoke) -> Result<Bl, Blr> {
    match i.rn {
        None => Ok(Bl { callee: PcRel::Symbol(i.callee.clone()), ..Bl::default() }),
        Some(rn) => Err(Blr { rn, ..Blr::default() }),
    }
}

impl<'a> AsmParse<'a> for Invoke {
    /// 汇编里读成 `bl` / `blr`
    const MNEMONICS: &'static [&'static str] = &[];

    fn asm_parse(_ctx: &Context, _ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        p.err("aarch64.invoke 不从汇编读")
    }
}

impl AsmPrint for Invoke {
    fn asm_print(&self, ctx: &Context, ssa: &StaticSingleAssignment<'_>, p: &AsmPrinter) -> Result<String, PrintError> {
        match as_call(self) {
            Ok(c) => c.asm_print(ctx, ssa, p),
            Err(c) => c.asm_print(ctx, ssa, p),
        }
    }
}

impl<'a> MCParse<'a> for Invoke {
    /// 机器码读成 `bl` / `blr`
    const MATCH: &'static [(u64, u64)] = &[];

    fn mc_parse(_ctx: &Context, _ssa: &mut StaticSingleAssignment<'_>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        p.err("aarch64.invoke 不从机器码读")
    }
}

impl MCPrint for Invoke {
    fn mc_print(&self, ctx: &Context, ssa: &StaticSingleAssignment<'_>, out: &mut McOut) -> Result<(), PrintError> {
        match as_call(self) {
            Ok(c) => c.mc_print(ctx, ssa, out)?,
            Err(c) => c.mc_print(ctx, ssa, out)?,
        }
        out.falls_to(self.dest);
        Ok(())
    }
}
