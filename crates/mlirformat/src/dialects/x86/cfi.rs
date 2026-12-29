//! `x86.cfi`：调用帧信息（伪 op，0 字节；汇编里是 `.cfi_*` 指令，同 LLVM 的 `CFI_INSTRUCTION`）。
//!
//! 寄存器分配在序言之后放上，说明从这里起帧的样子：规范帧地址（CFA）怎么算、被调用者保存的寄存器存在哪。
//! 目标文件按各 op 的偏移写进 `.eh_frame`（DWARF 调用帧信息，见 mlirtarget 的 `unwind.rs`）。
//! - `kind` 为 [`Cfi::DEF_CFA_OFFSET`]：CFA = 当前 CFA 寄存器 + `offset`（`.cfi_def_cfa_offset`）；
//! - [`Cfi::DEF_CFA`]：CFA = 寄存器 `reg` + `offset`（`.cfi_def_cfa`）；
//! - [`Cfi::OFFSET`]：寄存器 `reg` 的调用者的值存在 CFA + `offset` 处（`.cfi_offset`）。
//!
//! `reg` 是 DWARF 寄存器号（x86-64 DWARF：rax 0、rdx 1、rcx 2、rbx 3、rsi 4、rdi 5、rbp 6、rsp 7、r8–r15 为 8–15、返回地址 16、xmm0–15 为 17–32）。
//! - IR 文字：` 1, 19, -16`

use alloc::format;
use alloc::string::String;

use mlircontext::{Context, StaticSingleAssignment};

use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McCursor, McOut, MCParse, MCPrint, mlir, ParseError, PrintError};

/// 调用帧信息
#[mlir::op(
    "x86.cfi",
    format = "$kind `,` $reg `,` $offset attr-dict",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct Cfi {
    /// 种类（[`Cfi::DEF_CFA_OFFSET`] / [`Cfi::DEF_CFA`] / [`Cfi::OFFSET`]）
    pub kind: u8,
    /// DWARF 寄存器号
    pub reg: u16,
    /// 字节偏移
    pub offset: i64,
}

impl Cfi {
    /// CFA = 当前 CFA 寄存器 + `offset`
    pub const DEF_CFA_OFFSET: u8 = 0;
    /// CFA = 寄存器 `reg` + `offset`
    pub const DEF_CFA: u8 = 1;
    /// 寄存器 `reg` 存在 CFA + `offset` 处
    pub const OFFSET: u8 = 2;
}

/// DWARF 寄存器号的汇编名
fn reg_name(r: u16) -> String {
    const NAMES: [&str; 17] = ["rax", "rdx", "rcx", "rbx", "rsi", "rdi", "rbp", "rsp", "r8", "r9", "r10", "r11", "r12", "r13", "r14", "r15", "rip"];
    match r {
        0..=16 => format!("%{}", NAMES[usize::from(r)]),
        17..=32 => format!("%xmm{}", r - 17),
        _ => format!("{r}"),
    }
}

impl<'a> AsmParse<'a> for Cfi {
    const MNEMONICS: &'static [&'static str] = &[];

    fn asm_parse(_ctx: &Context, _ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        p.err("`.cfi_*` 指令不读成 op")
    }
}

impl AsmPrint for Cfi {
    fn asm_print(&self, _ctx: &Context, _ssa: &StaticSingleAssignment<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        Ok(match self.kind {
            Self::DEF_CFA_OFFSET => format!(".cfi_def_cfa_offset {}", self.offset),
            Self::DEF_CFA => format!(".cfi_def_cfa {}, {}", reg_name(self.reg), self.offset),
            Self::OFFSET => format!(".cfi_offset {}, {}", reg_name(self.reg), self.offset),
            k => return Err(PrintError::new(format!("x86.cfi：不认识的种类 {k}"))),
        })
    }
}

impl<'a> MCParse<'a> for Cfi {
    /// 机器码里没有它
    const MATCH: &'static [(u64, u64)] = &[];

    fn mc_parse(_ctx: &Context, _ssa: &mut StaticSingleAssignment<'_>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        p.err("x86.cfi 没有编码")
    }
}

impl MCPrint for Cfi {
    /// 0 字节：位置由 [`McOut::op_offsets`] 给出
    fn mc_print(&self, _ctx: &Context, _ssa: &StaticSingleAssignment<'_>, _out: &mut McOut) -> Result<(), PrintError> {
        Ok(())
    }
}
