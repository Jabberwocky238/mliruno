//! 栈操作一族的共用实现：`push`、`pop`（64 位寄存器）。不是 op。
//!
//! ```text
//! push  50+rd（REX.B 选 r8..r15）     pop  58+rd
//! ```
//!
//! - 编码写在各 op 的 `mcfmt`（Intel SDM 写法，见 `sdm.rs`），这里是汇编读写与字段 ↔ 操作数的转换。
//! - rsp 显式进出：`push` 读源寄存器与 rsp，结果是新的 rsp；`pop` 读 rsp，结果是目的寄存器与新的 rsp。
//! - IR 只有通用格式（寄存器在值的类型上）。

use alloc::format;
use alloc::string::String;
use alloc::vec;

use mlircontext::ValueId;

use super::common::{asm_gpr, gpr_of, gpr_read, name, phys};
use super::reg::{Gpr, RSP, Size};
use super::sdm::{Arg, Args, Decoded};
use crate::{AsmCursor, McCursor, ParseError, PrintError, SsaCfg};

/// 一族中的一个成员
#[derive(Debug, Clone, Copy)]
pub(super) struct Form {
    pub(super) op: &'static str,
    pub(super) pop: bool,
}

/// 各成员共有的字段
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Fields {
    /// `push` 的源寄存器
    pub(super) src: ValueId,
    /// 进来的 rsp
    pub(super) rsp: ValueId,
    /// `pop` 的目的寄存器
    pub(super) rd: Gpr,
}

/// 新的 rsp 的类型
pub(super) const SP: Gpr = Gpr::q(RSP);

impl Form {
    const fn mnemonic(&self) -> &'static str {
        if self.pop { "pop" } else { "push" }
    }

    pub(super) fn asm_parse<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Fields, ParseError> {
        if p.word()? != self.mnemonic() {
            return p.err(format!("不是 {}", self.mnemonic()));
        }
        let r = asm_gpr(p)?;
        if r.size != Size::Q {
            return p.err("只做 64 位寄存器");
        }
        if self.pop && r.num == Some(RSP) {
            return p.err("pop rsp 暂不支持");
        }
        p.end_line()?;
        let mut f = Fields::default();
        if !self.pop {
            f.src = p.read_reg(ssa, r.unit(), r.into());
        }
        f.rsp = p.read_reg(ssa, SP.unit(), SP.into());
        if self.pop {
            f.rd = r;
            p.def_reg(Some(r.unit()));
        }
        p.def_reg(Some(SP.unit()));
        Ok(f)
    }

    fn reg(&self, f: &Fields, ssa: &SsaCfg<'_>) -> Result<Gpr, PrintError> {
        if gpr_of(ssa, f.rsp, self.op)?.num != Some(RSP) {
            return Err(PrintError::new(format!("{}: 第二个 operand 须是 rsp", self.op)));
        }
        if self.pop { Ok(f.rd) } else { gpr_read(ssa, f.src, Size::Q, self.op) }
    }

    pub(super) fn asm_print(&self, f: &Fields, ssa: &SsaCfg<'_>) -> Result<String, PrintError> {
        Ok(format!("{} {}", self.mnemonic(), name(self.reg(f, ssa)?, self.op)?))
    }

    /// 字段换成按 Op/En 排的操作数
    pub(super) fn args(&self, f: &Fields, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let r = phys(self.reg(f, ssa)?, self.op)?;
        Ok(Args { size: 64, ops: vec![Arg::Reg(r)], ..Args::default() })
    }

    /// 由解码结果建字段：读寄存器、登记写入
    pub(super) fn from_sdm<'a>(&self, d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Fields, ParseError> {
        let [Arg::Reg(n)] = d.ops.as_slice() else { return p.err(format!("不是 {} 的编码", self.op)) };
        let r = Gpr::q(*n);
        if self.pop && r.num == Some(RSP) {
            return p.err("pop rsp 暂不支持");
        }
        let mut f = Fields::default();
        if !self.pop {
            f.src = p.read_reg(ssa, r.unit(), r.into());
        }
        f.rsp = p.read_reg(ssa, SP.unit(), SP.into());
        if self.pop {
            f.rd = r;
            p.def_reg(Some(r.unit()));
        }
        p.def_reg(Some(SP.unit()));
        Ok(f)
    }
}
