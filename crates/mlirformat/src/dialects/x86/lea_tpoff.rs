//! `x86.lea_tpoff`：线程局部量的 Local Exec 地址，`lea <r64>, [<r64> + <sym>@TPOFF]`（线程指针 + 符号在 TLS 块里相对它的偏移）。
//!
//! 编码同 `lea r64, [r64 + disp32]`（`REX.W 8D /r`，mod = 10，位移填 0），登记 fixup `tpoff32`，由 mlirtarget 成为
//! `R_X86_64_TPOFF32`。机器码读回是普通的 `lea`，所以不参与机器码判定（`MATCH` 为空）。

use alloc::format;
use alloc::string::String;

use mlircontext::{Context, StaticSingleAssignment, ValueId};

use super::common::{asm_gpr, gpr_read, name, phys};
use super::reg::{Gpr, Size};
use super::symbol::{PcRel, Symbol};
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McCursor, McOut, MCParse, MCPrint, mlir, ParseError, PrintError, Reg, Target};

/// `lea dst, [base + sym@TPOFF]`
#[mlir::op(
    "x86.lea_tpoff",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct LeaTpoff {
    /// 基址（线程指针，`fs:[0]` 读来的值）
    pub base: ValueId,
    /// 线程局部量（只用符号形式）
    #[attr]
    pub target: PcRel,
    /// 结果寄存器（64 位）
    #[dtype]
    pub dst: Gpr,
}

// 没有 custom 形式
impl crate::IRParse<'_> for LeaTpoff {}

impl crate::IRPrint for LeaTpoff {
    const PRINT: Option<crate::PrintFn<Self>> = None;
}

const OP: &str = "x86.lea_tpoff";

impl LeaTpoff {
    fn sym(&self) -> Result<&Symbol, PrintError> {
        match &self.target {
            PcRel::Symbol(s) => Ok(s),
            PcRel::Offset(_) => Err(PrintError::new(format!("{OP}：目标应是符号"))),
        }
    }
}

impl<'a> AsmParse<'a> for LeaTpoff {
    const MNEMONICS: &'static [&'static str] = &["lea"];

    fn asm_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        if p.word()? != "lea" {
            return p.err("不是 lea");
        }
        let dst = asm_gpr(p)?;
        p.expect(",")?;
        p.expect("[")?;
        let base = asm_gpr(p)?;
        p.expect("+")?;
        p.ws();
        let sym = Symbol::asm_parse(p)?;
        if !p.eat("@TPOFF") && !p.eat("@tpoff") {
            return p.err("不是 @TPOFF");
        }
        p.expect("]")?;
        p.end_line()?;
        if dst.size != Size::Q || base.size != Size::Q {
            return p.err("只能是 64 位寄存器");
        }
        let ty = base.ty(ssa.cfg().interners());
        let b = p.read_reg(ssa, base.unit(), ty);
        p.def_reg(Some(dst.unit()));
        Ok(Self { base: b, target: PcRel::Symbol(sym), dst, ..Self::default() })
    }
}

impl AsmPrint for LeaTpoff {
    fn asm_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        let base = gpr_read(ssa, self.base, Size::Q, OP)?;
        Ok(format!("lea {}, [{} + {}@TPOFF]", name(self.dst.with(Size::Q), OP)?, name(base, OP)?, self.sym()?.asm()))
    }
}

/// 机器码读回是普通的 `lea`（重定位不在指令字里），所以这里不参与判定
impl<'a> MCParse<'a> for LeaTpoff {
    const MATCH: &'static [(u64, u64)] = &[];

    fn mc_parse(_ctx: &Context, _ssa: &mut StaticSingleAssignment<'_>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        p.err("x86.lea_tpoff 不从机器码读入")
    }
}

impl MCPrint for LeaTpoff {
    fn mc_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, out: &mut McOut) -> Result<(), PrintError> {
        let sym = self.sym()?;
        let (d, b) = (phys(self.dst, OP)?, phys(gpr_read(ssa, self.base, Size::Q, OP)?, OP)?);
        if d >= 16 || b >= 16 {
            return Err(PrintError::new(format!("{OP}：r16 以上（APX）的寄存器还不支持")));
        }
        // REX.W R B；mod = 10（disp32），基址的低 3 位是 4（rsp / r12）时要 SIB（0x24：没有变址）
        out.bytes(&[0x48 | (d >> 3) << 2 | b >> 3, 0x8D, 0x80 | (d & 7) << 3 | (b & 7)]);
        if b & 7 == 4 {
            out.bytes(&[0x24]);
        }
        // 位移在指令里的字节位置：REX、操作码、ModRM（、SIB）之后
        let at = if b & 7 == 4 { 4 } else { 3 };
        out.bytes(&[0, 0, 0, 0]);
        out.fixup(at, super::X86Fixups::TPOFF32, Target::Symbol(sym.name.clone()), sym.addend);
        Ok(())
    }
}
