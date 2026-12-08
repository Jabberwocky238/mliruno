//! 块跳转一族的共用实现：`fallthrough`（伪 op）、`jmp_rel8` / `jmp_rel32`、`jcc_rel8` / `jcc_rel32`。不是 op。
//!
//! ```text
//! jmp_rel8   EB cb          jmp_rel32  E9 cd
//! jcc_rel8   70+cc cb       jcc_rel32  0F 80+cc cd
//! jcxz       E3 cb（16 位地址）  jecxz  67 E3 cb（32 位地址）  jrcxz  E3 cb（64 位模式）
//! xbegin     C7 F8 cd
//! ```
//!
//! - 编码写在各 op 的 `mcfmt`（Intel SDM 写法，见 `sdm.rs`），这里是汇编读写与字段 ↔ 操作数的转换。
//! - 远近跳转是不同的 op（SPEC 6.9）：汇编里不带长度的 `jmp .L` 读成 rel32，`jmp short .L` 读成 rel8；
//!   改写由 mlirpass 的 branch-relax 做。目标块经 fixup（`rel8` / `rel32`，PC 为指令末尾）回填。
//! - `jcc` 的条件是属性 `cond`（0..16，同编码：o no b ae e ne be a s ns p np l ge le g），读一个 `!x86.eflags`；
//!   它有两个 successor：跳转目标、落空目标（必须是布局上的下一块）。
//! - successor operand：最后两个（`jmp` / `fallthrough` 为一个）operand 分组依次是各 successor 的块参数。
//! - `jcxz` / `jecxz` / `jrcxz`：cx / ecx / rcx 为 0 时跳转，读那个寄存器（字段 `cnt`）；两个 successor 同 `jcc`。
//! - `xbegin`：开始事务，事务中止时转到目标（中止处理），否则落空；两个 successor 同 `jcc`（中止状态写 eax，不记）。
//! - IR 只有通用格式。

use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use mlircontext::{BlockId, ValueId};

use super::common::{CONDS, check_flags, cond_from, gpr_read};
use super::reg::{EFLAGS_UNIT, Eflags, Gpr, Size};
use super::sdm::{Arg, Args, Decoded, Rel};
use crate::{AsmCursor, AsmPrinter, McCursor, ParseError, PrintError, SsaCfg};

/// 一族中的成员
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    Fallthrough,
    Jmp,
    Jcc,
    /// `jcxz` / `jecxz` / `jrcxz`：计数寄存器的位宽
    Jcxz(Size),
    Xbegin,
}

#[derive(Debug, Clone, Copy)]
pub(super) struct Form {
    pub(super) op: &'static str,
    pub(super) kind: Kind,
    /// 位移 1 字节（否则 4 字节）
    pub(super) short: bool,
}

/// 各成员共有的字段（不用的为默认值）
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct Fields {
    /// `jcc` 读的条件标志；`jcxz` 一族读的计数寄存器
    pub(super) flags: ValueId,
    pub(super) cond: u8,
    pub(super) dest: BlockId,
    pub(super) dest_args: Vec<ValueId>,
    /// 落空目标（`jmp` / `fallthrough` 没有）
    pub(super) fall: BlockId,
    pub(super) fall_args: Vec<ValueId>,
}

/// `j<cc>` 的全部助记符（含别名）
pub(super) const JCC_MNEMONICS: &[&str] = &[
    "jo", "jno", "jb", "jae", "je", "jne", "jbe", "ja", "js", "jns", "jp", "jnp", "jl", "jge", "jle", "jg", "jc", "jnae", "jnb", "jnc", "jz", "jnz",
    "jna", "jnbe", "jpe", "jpo", "jnge", "jnl", "jng", "jnle",
];

impl Form {
    const fn conditional(&self) -> bool {
        matches!(self.kind, Kind::Jcc | Kind::Jcxz(_) | Kind::Xbegin)
    }

    /// 汇编里只有一种长度、不写 `short` 的
    const fn fixed_len(&self) -> bool {
        matches!(self.kind, Kind::Jcxz(_) | Kind::Xbegin)
    }

    pub(super) fn asm_parse<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Fields, ParseError> {
        let m = p.word()?;
        let mut f = Fields::default();
        match self.kind {
            Kind::Fallthrough => return p.err("fallthrough 不出现在汇编里"),
            Kind::Jmp if m == "jmp" => {}
            Kind::Jcxz(z) if m == jcxz_name(z) => {
                let g = Gpr::new(z, 1);
                f.flags = p.read_reg(ssa, g.unit(), g.into());
            }
            Kind::Xbegin if m == "xbegin" => {}
            Kind::Jcc => {
                let Some(c) = m.strip_prefix('j').and_then(cond_from) else { return p.err(format!("不是 {}", self.op)) };
                f.cond = c;
                f.flags = p.read_reg(ssa, EFLAGS_UNIT, Eflags.into());
            }
            _ => return p.err(format!("不是 {}", self.op)),
        }
        p.ws();
        let save = p.pos();
        let short = p.word().is_ok_and(|w| w == "short");
        if !short {
            p.reset(save);
        }
        if self.fixed_len() {
            if short {
                return p.err(format!("{} 不写 short", self.op));
            }
        } else if short != self.short {
            return p.err(if self.short { "rel8 要写 short" } else { "带 short 的是 rel8" });
        }
        f.dest = p.label(ssa)?;
        if self.conditional() {
            f.fall = p.next_block(ssa);
        }
        p.end_line()?;
        Ok(f)
    }

    pub(super) fn asm_print(&self, f: &Fields, ssa: &SsaCfg<'_>, pr: &AsmPrinter) -> Result<String, PrintError> {
        let short = if self.short { "short " } else { "" };
        Ok(match self.kind {
            Kind::Fallthrough => String::new(),
            Kind::Jmp => format!("jmp {short}{}", pr.label(f.dest)?),
            Kind::Jcc => {
                check_flags(ssa, f.flags, self.op)?;
                format!("j{} {short}{}", CONDS[usize::from(f.cond & 15)], pr.label(f.dest)?)
            }
            Kind::Jcxz(z) => {
                gpr_read(ssa, f.flags, z, self.op)?;
                format!("{} {}", jcxz_name(z), pr.label(f.dest)?)
            }
            Kind::Xbegin => format!("xbegin {}", pr.label(f.dest)?),
        })
    }

    /// 字段换成按 Op/En 排的操作数
    pub(super) fn args(&self, f: &Fields, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        if let Kind::Jcxz(z) = self.kind {
            gpr_read(ssa, f.flags, z, self.op)?;
        }
        if self.kind == Kind::Jcc {
            check_flags(ssa, f.flags, self.op)?;
            if f.cond >= 16 {
                return Err(PrintError::new(format!("{}: 条件码 {} 超出 0..16", self.op, f.cond)));
            }
        }
        let falls = self.conditional().then_some(f.fall);
        Ok(Args { ops: vec![Arg::Rel(Rel::Block(f.dest))], cc: f.cond, falls, ..Args::default() })
    }

    /// 由解码结果建字段：目标块（位移相对指令末尾）、条件标志
    pub(super) fn from_sdm<'a>(&self, d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Fields, ParseError> {
        let [Arg::Rel(Rel::Offset(rel))] = d.ops.as_slice() else { return p.err(format!("不是 {} 的编码", self.op)) };
        let mut f = Fields::default();
        match self.kind {
            Kind::Jcc => {
                f.cond = d.cc;
                f.flags = p.read_reg(ssa, EFLAGS_UNIT, Eflags.into());
            }
            Kind::Jcxz(z) => {
                let g = Gpr::new(z, 1);
                f.flags = p.read_reg(ssa, g.unit(), g.into());
            }
            _ => {}
        }
        f.dest = p.target(ssa, d.len as i64 + rel)?;
        if self.conditional() {
            f.fall = p.target(ssa, d.len as i64)?;
        }
        Ok(f)
    }
}

/// `jcxz` 一族按计数寄存器位宽的助记符
const fn jcxz_name(z: Size) -> &'static str {
    match z {
        Size::W => "jcxz",
        Size::D => "jecxz",
        _ => "jrcxz",
    }
}
