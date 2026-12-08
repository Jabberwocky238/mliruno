//! 直接调用 `call` 的实现（间接调用 / 跳转、返回由 `scripts/x86/gen_simd.py` 生成，见 `simd/`）。不是 op。
//!
//! ```text
//! call    E8 cd          目标是符号（fixup `plt32`）或已知位移（相对指令末尾）
//! ```
//!
//! - 编码写在各 op 的 `mcfmt`（Intel SDM 写法，见 `sdm.rs`），这里是汇编读写与字段 ↔ 操作数的转换。
//! - IR 只有通用格式；`call` 的目标是属性 `target`（`{symbol = @foo}` 或 `{offset = 16}`）。

use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use super::common::at_gpr;
use super::sdm::{Arg, Args, Decoded, Rel};
use super::symbol::PcRel;
use crate::{AsmCursor, McCursor, ParseError, PrintError, SsaCfg};

/// 一族中的成员
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    Call,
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
}

impl Form {
    const fn mnemonic(&self) -> &'static str {
        match self.kind {
            Kind::Call => "call",
        }
    }

    pub(super) fn asm_parse<'a>(&self, _ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Fields, ParseError> {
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
        }
        p.end_line()?;
        Ok(f)
    }

    pub(super) fn asm_print(&self, f: &Fields, _ssa: &SsaCfg<'_>) -> Result<String, PrintError> {
        Ok(match self.kind {
            Kind::Call => format!("call {}", f.target.asm()),
        })
    }

    /// 字段换成按 Op/En 排的操作数
    pub(super) fn args(&self, f: &Fields, _ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let (size, ops): (u8, Vec<Arg>) = match self.kind {
            Kind::Call => (
                0,
                vec![Arg::Rel(match &f.target {
                    PcRel::Symbol(s) => Rel::Symbol(s.clone()),
                    PcRel::Offset(o) => Rel::Offset(*o),
                })],
            ),
        };
        Ok(Args { size, ops, ..Args::default() })
    }

    /// 由解码结果建字段：读寄存器
    pub(super) fn from_sdm<'a>(&self, d: Decoded, _ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Fields, ParseError> {
        let mut f = Fields::default();
        match (self.kind, d.ops.as_slice()) {
            (Kind::Call, [Arg::Rel(Rel::Offset(o))]) => f.target = PcRel::Offset(*o),
            _ => return p.err(format!("不是 {} 的编码", self.op)),
        }
        Ok(f)
    }
}
