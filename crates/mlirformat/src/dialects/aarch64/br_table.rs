//! `aarch64.br_table`：跳转表分派（同 LLVM AArch64 的 `JumpTableDest16` + `BR`），稠密 `switch` 选指令的去向。
//!
//! 展开成 4 条指令加一张表（表紧跟在 `br` 后面，同一段 `.text` 里）：
//!
//! ```text
//! adr   x17, 1f                      // 表头（本 op 开头 + 16）
//! ldrsh x16, [x17, x16, lsl #1]      // 第 x16 项
//! add   x16, x17, x16, lsl #2        // 表头 + 项 × 4
//! br    x16
//! 1: .hword (目标 0 - 1b) / 4, ...   // 有符号半字，项数为奇数时补 2 字节对齐
//! ```
//!
//! - `index` 在 x16，已经零扩展、已经和表长比过（越界走 default 的比较在前面）；`scratch` 在 x17，只为占住 x17
//!   （展开时改写它），值不用。两个都是固定寄存器的 operand，寄存器分配不会把跨这条指令的值放进 x16 / x17。
//! - 终结 op，后继是表的各项（可以重复）；不带块参数。
//! - 表项由 fixup [`JT_ENTRY16`] 在整段编码排好布局后回填，目标块须在表头 ±128 KiB 内。
//! - 汇编、机器码只打印、不读（读回的是 `adr` / `ldrsh` / `add` / `br` 与数据，不知道是跳转表）。
//! - IR 文字：` %i, %t [^bb1, ^bb2, ^bb1] : !aarch64.x<16>, !aarch64.x<17>`

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{BlockId, Context, StaticSingleAssignment, ValueId};

use super::branch::{JT_ENTRY16, JT_ENTRY32};
use super::common::gpr_read;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McCursor, McOut, MCParse, MCPrint, mlir, ParseError, PrintError, Target};

/// 跳转表分派
#[mlir::op(
    "aarch64.br_table",
    format = "$index `,` $scratch `[` $targets `]` attr-dict `:` type($index) `,` type($scratch)",
    traits(IsTerminator, NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct BrTable {
    /// 表的下标（x16）
    #[dtype(reg = Gpr)]
    pub index: ValueId,
    /// 占住 x17（展开时改写）
    #[dtype(reg = Gpr)]
    pub scratch: ValueId,
    /// 表的各项
    pub targets: Vec<BlockId>,
}

const OP: &str = "aarch64.br_table";

/// `adr x17, #16`、`ldrsh x16, [x17, x16, lsl #1]`、`add x16, x17, x16, lsl #2`、`br x16`（llvm-mc -show-encoding）
const CODE: [u32; 4] = [0x1000_0091, 0x78B0_7A30, 0x8B10_0A30, 0xD61F_0200];
/// 32 位表项的形式：`adr x17, #16`、`ldrsw x16, [x17, x16, lsl #2]`、`add x16, x17, x16`、`br x16`（llvm-mc -show-encoding）
const CODE32: [u32; 4] = [0x1000_0091, 0xB8B0_7A30, 0x8B10_0230, 0xD61F_0200];
/// 表头相对本 op 开头的字节偏移
pub(super) const TABLE: usize = 16;
/// 所在函数的 op 超过这么多个（按每个 4 字节估，留出伪指令展开的余量）时表项用 32 位：16 位表项只够 ±128 KiB
/// （同 LLVM 按距离选表项宽度；rust-analyzer hir-ty 的 exec_intrinsic 表项距离 135388 字节）
const WIDE_OPS: usize = 16384;

impl BrTable {
    /// 下标寄存器（x16）
    pub const INDEX: u8 = 16;
    /// 占位 / 表头寄存器（x17）
    pub const SCRATCH: u8 = 17;

    /// 下标在 x16、占位在 x17；或者下标在 x0 ~ x15、占位就是下标本身（x16 / x17 由寄存器分配当作被破坏）。给出下标寄存器号
    fn check(&self, ssa: &StaticSingleAssignment<'_>) -> Result<u8, PrintError> {
        let i = gpr_read(ssa, self.index, true, OP)?;
        let s = gpr_read(ssa, self.scratch, true, OP)?;
        match (i.num, s.num) {
            (Some(Self::INDEX), Some(Self::SCRATCH)) => Ok(Self::INDEX),
            (Some(n), _) if n < Self::INDEX && self.scratch == self.index => Ok(n),
            _ => Err(PrintError::new(format!("{OP}：下标须在 x16、占位须在 x17，或下标在 x0 ~ x15、占位同下标"))),
        }
    }

    /// 所在函数大到 16 位表项可能放不下：用 32 位表项（[`WIDE_OPS`]）
    fn wide(&self, ssa: &StaticSingleAssignment<'_>) -> bool {
        let Some(&b) = self.targets.first() else { return false };
        let Some(r) = ssa.block(b).parent() else { return false };
        ssa.region(r).blocks().iter().map(|&x| ssa.block(x).ops().count()).sum::<usize>() > WIDE_OPS
    }
}

impl<'a> AsmParse<'a> for BrTable {
    const MNEMONICS: &'static [&'static str] = &[];

    fn asm_parse(_ctx: &Context, _ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        p.err("br_table 不从汇编读")
    }
}

impl AsmPrint for BrTable {
    fn asm_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, p: &AsmPrinter) -> Result<String, PrintError> {
        let n = self.check(ssa)?;
        if self.wide(ssa) {
            let mut s = format!("adr x17, 1f\n\tldrsw x16, [x17, x{n}, lsl #2]\n\tadd x16, x17, x16\n\tbr x16\n1:");
            for &b in &self.targets {
                s.push_str(&format!("\n\t.word {} - 1b", p.label(b)?));
            }
            return Ok(s);
        }
        let mut s = format!("adr x17, 1f\n\tldrsh x16, [x17, x{n}, lsl #1]\n\tadd x16, x17, x16, lsl #2\n\tbr x16\n1:");
        for &b in &self.targets {
            s.push_str(&format!("\n\t.hword ({} - 1b) >> 2", p.label(b)?));
        }
        if self.targets.len() % 2 == 1 {
            s.push_str("\n\t.p2align 2");
        }
        Ok(s)
    }
}

impl<'a> MCParse<'a> for BrTable {
    const MATCH: &'static [(u64, u64)] = &[];

    fn mc_parse(_ctx: &Context, _ssa: &mut StaticSingleAssignment<'_>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        p.err("br_table 不从机器码读")
    }
}

impl MCPrint for BrTable {
    fn mc_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, out: &mut McOut) -> Result<(), PrintError> {
        let n = self.check(ssa)?;
        if self.wide(ssa) {
            for (k, w) in CODE32.into_iter().enumerate() {
                out.u32_le(if k == 1 { (w & !(0x1F << 16)) | (u32::from(n) << 16) } else { w });
            }
            for (k, &b) in self.targets.iter().enumerate() {
                out.fixup(TABLE + 4 * k, JT_ENTRY32, Target::Block(b), 0);
                out.bytes(&[0, 0, 0, 0]);
            }
            return Ok(());
        }
        for (k, w) in CODE.into_iter().enumerate() {
            // `ldrsh` 的 Rm 是下标寄存器
            out.u32_le(if k == 1 { (w & !(0x1F << 16)) | (u32::from(n) << 16) } else { w });
        }
        for (k, &b) in self.targets.iter().enumerate() {
            out.fixup(TABLE + 2 * k, JT_ENTRY16, Target::Block(b), 0);
            out.bytes(&[0, 0]);
        }
        if self.targets.len() % 2 == 1 {
            out.bytes(&[0, 0]);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Reg;
    use mlircontext::ControlFlowGraph;

    /// 4 条指令的编码、每项一条 JT_ENTRY16、奇数项补齐
    #[test]
    fn layout() {
        let ctx = Context::new();
        let mut cfg = ControlFlowGraph::new(&ctx);
        let mut ssa = StaticSingleAssignment::new(&mut cfg);
        let h_ty = crate::dialects::aarch64::reg::Gpr::x(BrTable::INDEX).ty(ssa.cfg().interners());
        let index = ssa.forward(h_ty);
        let h_ty = crate::dialects::aarch64::reg::Gpr::x(BrTable::SCRATCH).ty(ssa.cfg().interners());
        let scratch = ssa.forward(h_ty);
        let b = ssa.create_block();
        let mut out = McOut::new();
        BrTable { index, scratch, targets: alloc::vec![b, b, b], ..BrTable::default() }.mc_print(&ctx, &ssa, &mut out).unwrap();
        assert_eq!(&out.as_bytes()[..4], &0x1000_0091u32.to_le_bytes());
        assert_eq!(out.as_bytes().len(), 16 + 8);
        assert_eq!(out.fixups().len(), 3);
        assert!(out.fixups().iter().all(|f| f.kind == JT_ENTRY16));
    }
}
