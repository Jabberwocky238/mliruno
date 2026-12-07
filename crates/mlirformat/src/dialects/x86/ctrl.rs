//! 调用与间接跳转一族的共用实现：`call`、`call_r`、`jmp_r`（`ret` 见 `ret.rs`）。不是 op。
//!
//! ```text
//! call    E8 cd          目标是符号（fixup `plt32`）或已知位移（相对指令末尾）
//! call_r  FF /2（mod 11）读 64 位寄存器
//! jmp_r   FF /4（mod 11）间接跳转，终结 op，没有 successor
//! ```
//!
//! - 编码写在各 op 的 `mcfmt`（Intel SDM 写法，见 `sdm.rs`），这里是汇编读写与字段 ↔ 操作数的转换。
//! - IR 只有通用格式；`call` 的目标是属性 `target`（`{symbol = @foo}` 或 `{offset = 16}`）。

use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use mlircontext::ValueId;

use super::common::{asm_gpr, at_gpr, gpr_read, name, phys};
use super::reg::{Gpr, Size};
use super::sdm::{Arg, Args, Decoded, Rel};
use super::symbol::PcRel;
use crate::{AsmCursor, McCursor, ParseError, PrintError, SsaCfg};

/// 一族中的成员
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    Call,
    CallR,
    JmpR,
}

#[derive(Debug, Clone, Copy)]
pub(super) struct Form {
    pub(super) op: &'static str,
    pub(super) kind: Kind,
}

/// 各成员共有的字段（不用的为默认值）
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct Fields {
    /// `call` 的目标
    pub(super) target: PcRel,
    /// `call_r` / `jmp_r` 的目标寄存器
    pub(super) src: ValueId,
}

impl Form {
    const fn mnemonic(&self) -> &'static str {
        match self.kind {
            Kind::Call | Kind::CallR => "call",
            Kind::JmpR => "jmp",
        }
    }

    pub(super) fn asm_parse<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Fields, ParseError> {
        if p.word()? != self.mnemonic() {
            return p.err(format!("不是 {}", self.op));
        }
        let mut f = Fields::default();
        match self.kind {
            Kind::Call => {
                if at_gpr(p) {
                    return p.err("寄存器目标是 call_r");
                }
                f.target = PcRel::asm_parse(p)?;
                if let PcRel::Offset(o) = f.target
                    && i32::try_from(o).is_err()
                {
                    return p.err("位移超出 32 位");
                }
            }
            Kind::CallR | Kind::JmpR => {
                if !at_gpr(p) {
                    return p.err("应为寄存器");
                }
                let r = asm_gpr(p)?;
                if r.size != Size::Q {
                    return p.err("应为 64 位寄存器");
                }
                f.src = p.read_reg(ssa, r.unit(), r.into());
            }
        }
        p.end_line()?;
        Ok(f)
    }

    pub(super) fn asm_print(&self, f: &Fields, ssa: &SsaCfg<'_>) -> Result<String, PrintError> {
        Ok(match self.kind {
            Kind::Call => format!("call {}", f.target.asm()),
            Kind::CallR | Kind::JmpR => format!("{} {}", self.mnemonic(), name(gpr_read(ssa, f.src, Size::Q, self.op)?, self.op)?),
        })
    }

    /// 字段换成按 Op/En 排的操作数
    pub(super) fn args(&self, f: &Fields, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let (size, ops): (u8, Vec<Arg>) = match self.kind {
            Kind::Call => (
                0,
                vec![Arg::Rel(match &f.target {
                    PcRel::Symbol(s) => Rel::Symbol(s.clone()),
                    PcRel::Offset(o) => Rel::Offset(*o),
                })],
            ),
            Kind::CallR | Kind::JmpR => (64, vec![Arg::Reg(phys(gpr_read(ssa, f.src, Size::Q, self.op)?, self.op)?)]),
        };
        Ok(Args { size, ops, ..Args::default() })
    }

    /// 由解码结果建字段：读寄存器
    pub(super) fn from_sdm<'a>(&self, d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Fields, ParseError> {
        let mut f = Fields::default();
        match (self.kind, d.ops.as_slice()) {
            (Kind::Call, [Arg::Rel(Rel::Offset(o))]) => f.target = PcRel::Offset(*o),
            (Kind::CallR | Kind::JmpR, [Arg::Reg(r)]) => {
                let g = Gpr::q(*r);
                f.src = p.read_reg(ssa, g.unit(), g.into());
            }
            _ => return p.err(format!("不是 {} 的编码", self.op)),
        }
        Ok(f)
    }
}
