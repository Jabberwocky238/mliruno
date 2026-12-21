//! 上游 MLIR x86 方言的 `x86.amx.tile_store`：AMX `tilestored`。

#[allow(unused_imports)]
use mlircontext::{Attribute, Type, ValueId};

use alloc::format;
use alloc::string::String;

#[allow(unused_imports)]
use crate::{mlir, Cursor, IRParse, IRPrint, ParseError, Printer, SsaCfg};
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, MCParse, MCPrint, McCursor, McOut, PrintError, Reg};
use mlircontext::Context;

use super::vex::{M0F38, PF3, Raw, addr_text, asm_addr, decode_exact, gpr_num, mem, plain_mem, read_addr, vex3_pattern};
use super::vreg::Tmm;

#[mlir::op(
    "x86.amx.tile_store",
    format = "$base `[` $indices `]` `,` $val (`,` $stride^)? attr-dict `:` type($base) `,` qualified(type($val))",
    generic_when = Self::reg_form,
    traits(AttrSizedOperandSegments, X86IntrinsicOp)
)]
#[derive(PartialEq)]
pub struct TileStoreOp {
    pub base: ValueId,
    #[dtype(is = index)]
    pub indices: Vec<ValueId>,
    pub val: ValueId,
    #[dtype(is = index)]
    pub stride: Option<ValueId>,
}

// ---- 汇编 / 机器码：寄存器分配后的身份 ----
//
// AMX-TILE `VEX.128.F3.0F38.W0 4B !(11):rrr:100`（MR，sibmem）：`tilestored [base + stride], tmm`。
// 寄存器形式里 `val` 是 tile 寄存器、`base` 是地址寄存器、`indices` 为空（地址已算好）、`stride` 是步长寄存器。

const OP: &str = "x86.amx.tile_store";

impl TileStoreOp {
    /// 寄存器形式（分配寄存器之后）：IR 一律写通用格式。本 op 没有结果，看存的 tile
    fn reg_form(&self, ssa: &SsaCfg<'_>) -> bool {
        super::vreg::is_reg(ssa.value(self.val).ty())
    }

    fn raw(&self, ssa: &SsaCfg<'_>) -> Result<Raw, PrintError> {
        let (true, Some(stride)) = (self.indices.is_empty(), self.stride) else {
            return Err(PrintError::new(format!("{OP}: 寄存器形式须没有下标、带步长（地址已算好）")));
        };
        let t = match Tmm::from_type(ssa.value(self.val).ty()) {
            Ok(Tmm { num: Some(n), .. }) => n,
            _ => return Err(PrintError::new(format!("{OP}: 寄存器尚未分配（{} 不是已分配的 tile 寄存器）", ssa.value(self.val).ty()))),
        };
        let (base, index) = (gpr_num(ssa, self.base, OP)?, gpr_num(ssa, stride, OP)?);
        Ok(Raw { map: M0F38, pp: PF3, opcode: 0x4B, reg: t, rm: mem(base, Some(index)), ..Raw::default() })
    }

    /// 读到的物理编号建成 op：地址、步长、tile 都是读
    fn build<'a>(ssa: &mut SsaCfg<'a>, read: &mut impl FnMut(&mut SsaCfg<'a>, u32, mlircontext::Type<'a>) -> ValueId, base: u8, index: u8, t: u8) -> Self {
        let base = read_addr(ssa, read, base, None);
        let stride = read_addr(ssa, read, index, None);
        let tr = Tmm::new(t, None);
        let val = read(ssa, tr.unit(), tr.to_type());
        Self { base, indices: alloc::vec::Vec::new(), val, stride: Some(stride), ..Self::default() }
    }
}

impl<'a> AsmParse<'a> for TileStoreOp {
    const MNEMONICS: &'static [&'static str] = &["tilestored"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        if p.word()? != "tilestored" {
            return p.err("不是 tilestored");
        }
        let (base, index) = asm_addr(p)?;
        let Some(index) = index else { return p.err("tilestored：地址须是 [base + stride]") };
        p.expect(",")?;
        let w = p.word()?;
        let Some(Tmm { num: Some(t), .. }) = Tmm::from_asm(w) else { return p.err(format!("tilestored：应为 tile 寄存器，读到 `{w}`")) };
        p.end_line()?;
        let (Some(b), Some(i)) = (base.num, index.num) else { return p.err("tilestored：地址寄存器不对") };
        Ok(Self::build(ssa, &mut |s, u, ty| p.read_reg(s, u, ty), b, i, t))
    }
}

impl AsmPrint for TileStoreOp {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        let r = self.raw(ssa)?;
        let Some((base, index)) = plain_mem(&r.rm) else { unreachable!() };
        Ok(format!("tilestored {}, {}", addr_text(base, index), Tmm::new(r.reg, None).asm_name().unwrap_or_default()))
    }
}

impl<'a> MCParse<'a> for TileStoreOp {
    const MATCH: &'static [(u64, u64)] = &[vex3_pattern(M0F38, PF3, Some(false), 0x4B, false)];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        let (r, n) = decode_exact(p, false, OP)?;
        let (false, M0F38, PF3, false, 0, 0x4B, 0, Some((base, Some(index)))) = (r.evex, r.map, r.pp, r.w, r.l, r.opcode, r.vvvv, plain_mem(&r.rm)) else {
            return p.err(format!("不是 {OP} 的编码"));
        };
        if r.reg >= 8 {
            return p.err(format!("{OP}：tile 寄存器只有 tmm0..tmm7"));
        }
        p.advance(n);
        Ok(Self::build(ssa, &mut |s, u, ty| p.read_reg(s, u, ty), base, index, r.reg))
    }
}

impl MCPrint for TileStoreOp {
    fn mc_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, out: &mut McOut) -> Result<(), PrintError> {
        self.raw(ssa)?.emit(out, OP)
    }
}

#[cfg(test)]
mod tests {
    use crate::dialects::x86::test_util::{check_asm_mc_plain, rejects_asm_plain};
    use super::*;

    /// 参考编码来自 llvm-mc -triple=x86_64 -x86-asm-syntax=intel -output-asm-variant=1 -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc_plain::<TileStoreOp>(&[
            ("tilestored [rsi + rdi], tmm2", &[0xC4, 0xE2, 0x7A, 0x4B, 0x14, 0x3E]),
            ("tilestored [r8 + r9], tmm3", &[0xC4, 0x82, 0x7A, 0x4B, 0x1C, 0x08]),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm_plain::<TileStoreOp>(&["tilestored [rax], tmm1", "tilestored [rax + rcx], xmm1", "tilestored [eax + ecx], tmm1"]);
    }
}
