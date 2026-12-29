//! `aarch64.sysp`：SYSP（128 位系统指令），`sysp #op1, Cn, Cm, #op2{, Xt, Xt+1}`；别名 `tlbip <op>, Xt, Xt+1`。
//!
//! 寄存器是一对相邻的 x 寄存器（Xt 为偶数），或者 xzr, xzr（编码 Rt = 31，`sysp` 写法里省略）。
//! 编号与别名表见 `sysop.rs`。机器码只编 Rt，所以汇编 / 机器码手写。

use alloc::format;
use alloc::string::String;

use mlircontext::{Context, StaticSingleAssignment, ValueId};

use super::common::{asm_gpr, gpr_read, name, phys};
use super::reg::{Gpr, R31};
use super::sysop::{parse_generic, parse_tlbip, print_generic, tlbip_name};
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McCursor, McOut, MCParse, MCPrint, mlir, ParseError, PrintError, Reg};

/// SYSP
#[mlir::op(
    "aarch64.sysp",
    format = "$sysop `,` $rt `,` $rt2 attr-dict `:` type($rt) `,` type($rt2)",
    traits(VolatileWrite)
)]
#[derive(PartialEq)]
pub struct Sysp {
    /// 14 位操作编号（op1:CRn:CRm:op2）
    pub sysop: u16,
    /// 寄存器对的第一个 Xt（偶数；不带时为 xzr）
    #[dtype(reg = GprX)]
    pub rt: ValueId,
    /// 寄存器对的第二个 Xt+1（不带时为 xzr）
    #[dtype(reg = GprX)]
    pub rt2: ValueId,
}

const OP: &str = "aarch64.sysp";
const BITS: u32 = 0xD548_0000;
const MASK: u32 = 0xFFF8_0000;

/// 寄存器对：（Xt，Xt+1）编号须为（偶数 n，n + 1）或（31，31）
fn pair_ok(a: Option<u8>, b: Option<u8>) -> bool {
    match (a, b) {
        (Some(31), Some(31)) => true,
        (Some(a), Some(b)) => a % 2 == 0 && a < 30 && b == a + 1,
        _ => false,
    }
}

impl Sysp {
    /// 读入寄存器对（编号 `t`、`t + 1`，31 为 xzr, xzr）
    fn read_pair(&mut self, t: u8, read: &mut dyn FnMut(Gpr) -> ValueId) {
        let (a, b) = if t == 31 { (Gpr::x(31), Gpr::x(31)) } else { (Gpr::x(t), Gpr::x(t + 1)) };
        self.rt = read(a);
        self.rt2 = read(b);
    }

    fn regs(&self, ssa: &StaticSingleAssignment<'_>) -> Result<(Gpr, Gpr), PrintError> {
        let (a, b) = (gpr_read(ssa, self.rt, true, OP)?, gpr_read(ssa, self.rt2, true, OP)?);
        if !pair_ok(a.num, b.num) {
            return Err(PrintError::new(format!("{OP}: 寄存器须为相邻的一对（偶数起）或 xzr, xzr")));
        }
        Ok((a, b))
    }
}

impl<'a> AsmParse<'a> for Sysp {
    const MNEMONICS: &'static [&'static str] = &["sysp", "tlbip"];

    fn asm_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        let m = p.word()?;
        let tlbip = match m {
            "sysp" => false,
            "tlbip" => true,
            _ => return p.err(format!("不是 sysp：`{m}`")),
        };
        let sysop = if tlbip { parse_tlbip(p)? } else { parse_generic(p)? };
        let t = if p.eat(",") {
            let a = asm_gpr(p, R31::Zr)?;
            p.expect(",")?;
            let b = asm_gpr(p, R31::Zr)?;
            if !a.wide || !b.wide || !pair_ok(a.num, b.num) {
                return p.err("寄存器须为相邻的一对 x 寄存器（偶数起）或 xzr, xzr");
            }
            a.num.unwrap_or(31)
        } else if tlbip {
            return p.err("tlbip 要一对寄存器");
        } else {
            31
        };
        p.end_line()?;
        let mut s = Self { sysop, ..Self::default() };
        s.read_pair(t, &mut |g| {
            let ty = g.ty(ssa.cfg().interners());
            p.read_reg(ssa, g.unit(R31::Zr), ty)
        });
        Ok(s)
    }
}

impl AsmPrint for Sysp {
    fn asm_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        let (a, b) = self.regs(ssa)?;
        let pair = format!("{}, {}", name(a, R31::Zr, OP)?, name(b, R31::Zr, OP)?);
        Ok(match tlbip_name(self.sysop) {
            Some(n) => format!("tlbip {n}, {pair}"),
            None if a.num == Some(31) => format!("sysp {}", print_generic(self.sysop)),
            None => format!("sysp {}, {pair}", print_generic(self.sysop)),
        })
    }
}

impl<'a> MCParse<'a> for Sysp {
    const MATCH: &'static [(u64, u64)] = &[(MASK as u64, BITS as u64)];

    fn mc_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        let Some(word) = p.peek_u32_le() else { return p.err("不足 4 字节") };
        let t = (word & 31) as u8;
        if word & MASK != BITS || (t != 31 && (t % 2 != 0 || t >= 30)) {
            return p.err("不是 sysp 的编码");
        }
        p.advance(4);
        let mut s = Self { sysop: (word >> 5 & 0x3FFF) as u16, ..Self::default() };
        s.read_pair(t, &mut |g| {
            let ty = g.ty(ssa.cfg().interners());
            p.read_reg(ssa, g.unit(R31::Zr), ty)
        });
        Ok(s)
    }
}

impl MCPrint for Sysp {
    fn mc_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, out: &mut McOut) -> Result<(), PrintError> {
        let (a, _) = self.regs(ssa)?;
        out.bytes(&(BITS | u32::from(self.sysop) << 5 | phys(a, OP)?).to_le_bytes());
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use crate::dialects::aarch64::test_util::{check_asm_mc, rejects_asm};
    use super::*;

    /// 参考编码来自 llvm-mc -triple=aarch64 -mattr=+d128 -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<Sysp>(&[
            ("tlbip vae1os, x0, x1", 0xD548_8120),
            ("tlbip vae1, xzr, xzr", 0xD548_873F),
            ("sysp #0, c2, c0, #0, x0, x1", 0xD548_2000),
            ("sysp #0, c2, c0, #0", 0xD548_201F),
            ("tlbip ripas2e1, x4, x5", 0xD54C_8444),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Sysp>(&["tlbip vae1os", "tlbip vae1os, x1, x2", "tlbip vae1os, x0, x2", "tlbip foo, x0, x1", "sysp #0, c2, c0, #0, w0, w1"]);
    }
}
