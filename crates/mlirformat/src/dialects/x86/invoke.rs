//! `x86.invoke`：可能展开的调用（终结 op，同 aarch64 的 `aarch64.invoke`）：`call <symbol>` 或 `call <r64>`，正常返回落到
//! 布局上的下一块（`dest`，须紧接在后），展开时由展开器跳到落地块（`unwind`，见 [`LandingPad`](super::LandingPad)）。
//!
//! - 是调用也是终结 op：调用之后、跳转之前没有别的指令。
//! - 隐式读写同 `x86.call`；隐式写总含 rax / rdx（展开到落地块时那里是异常指针 / 选择子）。
//! - operand 分组：函数指针（0 或 1 个）、调用时的 rsp（经寄存器调用时 1 个）、隐式读、`dest` 的块参数、`unwind` 的块参数。
//! - 机器码同 `call rel32`（`E8`，fixup `plt32`）/ `call r64`（`FF /2`）；这里直接用它们的编码；反汇编读成它们（不登记匹配）。
//! - IR 文字：` @foo implicit(%a : !x86.r64<7>) to ^bb1 unwind ^bb2 : -> !x86.r64<0>, !x86.r64<2>`；
//!   间接调用为 ` %f, %rsp implicit(..) to .. unwind .. : <%f 的类型>, <%rsp 的类型> -> ..`；块参数写作 `^bb1(%x : t)`

use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Attr, AttrData, BlockId, Context, StaticSingleAssignment, Ty, ValueId};

use super::symbol::{PcRel, Symbol};
use super::{Call, CallR64};
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McCursor, McOut, MCParse, MCPrint, mlir, ParseError, PrintError};

/// 可能展开的调用
#[mlir::op(
    "x86.invoke",
    format = "($rn^ `,` $rsp):($callee)? (`implicit` `(` $implicit_uses^ `:` type($implicit_uses) `)`)? `to` $dest (`(` $dest_args^ `:` type($dest_args) `)`)? `unwind` $unwind (`(` $unwind_args^ `:` type($unwind_args) `)`)? attr-dict `:` (type($rn)^ `,` type($rsp))? `->` type($implicit_defs)",
    traits(IsTerminator, FlatSymbolRefAttr(callee))
)]
#[derive(PartialEq)]
pub struct Invoke {
    /// 被调函数（`rn` 为 `None` 时）
    pub callee: Option<Attr>,
    /// 经寄存器调用时的函数指针
    pub rn: Option<ValueId>,
    /// 经寄存器调用时的 rsp（隐式读）
    pub rsp: Option<ValueId>,
    /// 隐式读（调用参数所在的物理寄存器）
    pub implicit_uses: Vec<ValueId>,
    /// 隐式写（返回值所在的物理寄存器，及 rax / rdx）
    #[dtype]
    pub implicit_defs: Vec<Ty>,
    /// 正常返回（布局上的下一块）
    pub dest: BlockId,
    pub dest_args: Vec<ValueId>,
    /// 落地块
    pub unwind: BlockId,
    pub unwind_args: Vec<ValueId>,
}

/// 同样编码的普通调用（`call rel32` / `call r64`；隐式读写不进编码，不带）
fn as_call(ctx: &Context, i: &Invoke) -> Result<Result<Call, CallR64>, PrintError> {
    if let Some(src1) = i.rn {
        return Ok(Err(CallR64 { src1, rsp: i.rsp.ok_or_else(|| PrintError::new("x86.invoke: 间接调用没有 rsp"))?, ..CallR64::default() }));
    }
    let Some(AttrData::SymbolRef(s)) = i.callee.map(|a| ctx.attr_data(a)) else { return Err(PrintError::new("x86.invoke: 没有被调函数")) };
    let name = s.last().map(|&n| String::from(ctx.sym_str(n))).unwrap_or_default();
    Ok(Ok(Call { target: PcRel::Symbol(Symbol { name, addend: 0 }), ..Call::default() }))
}

impl<'a> AsmParse<'a> for Invoke {
    /// 汇编里读成 `call`
    const MNEMONICS: &'static [&'static str] = &[];

    fn asm_parse(_ctx: &Context, _ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        p.err("x86.invoke 不从汇编读")
    }
}

impl AsmPrint for Invoke {
    fn asm_print(&self, ctx: &Context, ssa: &StaticSingleAssignment<'_>, p: &AsmPrinter) -> Result<String, PrintError> {
        match as_call(ctx, self)? {
            Ok(c) => c.asm_print(ctx, ssa, p),
            Err(c) => c.asm_print(ctx, ssa, p),
        }
    }
}

impl<'a> MCParse<'a> for Invoke {
    /// 机器码读成 `call`
    const MATCH: &'static [(u64, u64)] = &[];

    fn mc_parse(_ctx: &Context, _ssa: &mut StaticSingleAssignment<'_>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        p.err("x86.invoke 不从机器码读")
    }
}

impl MCPrint for Invoke {
    fn mc_print(&self, ctx: &Context, ssa: &StaticSingleAssignment<'_>, out: &mut McOut) -> Result<(), PrintError> {
        match as_call(ctx, self)? {
            Ok(c) => c.mc_print(ctx, ssa, out)?,
            Err(c) => c.mc_print(ctx, ssa, out)?,
        }
        out.falls_to(self.dest);
        Ok(())
    }
}
