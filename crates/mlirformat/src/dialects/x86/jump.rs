//! 块跳转一族的共用实现：`fallthrough`（伪 op）、`jmp_rel8` / `jmp_rel32`、`jcc_rel8` / `jcc_rel32`。不是 op。
//!
//! ```text
//! jmp_rel8   EB cb          jmp_rel32  E9 cd
//! jcc_rel8   70+cc cb       jcc_rel32  0F 80+cc cd
//! jcxz       E3 cb（16 位地址）  jecxz  67 E3 cb（32 位地址）  jrcxz  E3 cb（64 位模式）
//! xbegin     C7 F8 cd
//! ```
//!
//! - 编码写在各 op 的 `mcfmt`（Intel SDM 写法，见 `sdm.rs`），这里是汇编读写与字段 ↔ 操作数的转换（[`JumpInsn`] 的缺省方法）。
//! - 远近跳转是不同的 op（SPEC 6.9）：汇编里不带长度的 `jmp .L` 读成 rel32，`jmp short .L` 读成 rel8；
//!   选指令只用 rel32，二者之间没有自动改写。目标块经 fixup（`rel8` / `rel32`，PC 为指令末尾）回填。
//! - `jcc` 的条件是属性 `cond`（0..16，同编码：o no b ae e ne be a s ns p np l ge le g），读一个 `!x86.eflags`；
//!   它有两个 successor：跳转目标、落空目标（必须是布局上的下一块）。
//! - successor operand：最后两个（`jmp` / `fallthrough` 为一个）operand 分组依次是各 successor 的块参数。
//! - `jcxz` / `jecxz` / `jrcxz`：cx / ecx / rcx 为 0 时跳转，读那个寄存器（字段 `cnt`）；两个 successor 同 `jcc`。
//! - `xbegin`：开始事务，事务中止时转到目标（中止处理），否则落空；两个 successor 同 `jcc`（中止状态写 eax，不记）。
//! - IR 只有通用格式。

use alloc::format;
use alloc::string::String;
use alloc::vec;

use mlircontext::{BlockId, Op, StaticSingleAssignment, ValueId};

use super::common::{CONDS, check_flags, cond_from, gpr_read};
use super::reg::{EFLAGS_UNIT, Eflags, Gpr, Size};
use super::sdm::{Arg, Args, Decoded, Rel};
use crate::{AsmCursor, AsmPrinter, McCursor, ParseError, PrintError, Reg};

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

/// 块跳转一族的 op：公共读写（[`JumpInsn::jump_asm_parse`] 等）用到的字段访问器与构造。各 op 自己实现，读的就是它的字段
pub(super) trait JumpInsn: Op + Default {
    /// 这个成员的编码形式
    const FORM: Form;

    /// `jcc` 读的条件标志；`jcxz` 一族读的计数寄存器（其余没有）
    fn flags(&self) -> ValueId {
        ValueId::default()
    }

    /// `jcc` 的条件码
    fn cond(&self) -> u8 {
        0
    }

    fn dest(&self) -> BlockId;

    /// 落空目标（`jmp` / `fallthrough` 没有）
    fn fall(&self) -> BlockId {
        BlockId::default()
    }

    /// 读到的条件标志 / 计数寄存器、条件码、目标、落空目标建成 op（块参数由建 op 处另填）
    fn build(flags: ValueId, cond: u8, dest: BlockId, fall: BlockId) -> Self;

    fn jump_asm_parse<'a>(ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        let form = Self::FORM;
        let m = p.word()?;
        let (mut flags, mut cond, mut fall) = (ValueId::default(), 0, BlockId::default());
        match form.kind {
            Kind::Fallthrough => return p.err("fallthrough 不出现在汇编里"),
            Kind::Jmp if m == "jmp" => {}
            Kind::Jcxz(z) if m == jcxz_name(z) => {
                let g = Gpr::new(z, 1);
                let ty = g.ty(ssa.cfg().interners());
                flags = p.read_reg(ssa, g.unit(), ty);
            }
            Kind::Xbegin if m == "xbegin" => {}
            Kind::Jcc => {
                let Some(c) = m.strip_prefix('j').and_then(cond_from) else { return p.err(format!("不是 {}", form.op)) };
                cond = c;
                let ty = Eflags.ty(ssa.cfg().interners());
                flags = p.read_reg(ssa, EFLAGS_UNIT, ty);
            }
            _ => return p.err(format!("不是 {}", form.op)),
        }
        p.ws();
        let save = p.pos();
        let short = p.word().is_ok_and(|w| w == "short");
        if !short {
            p.reset(save);
        }
        if form.fixed_len() {
            if short {
                return p.err(format!("{} 不写 short", form.op));
            }
        } else if short != form.short {
            return p.err(if form.short { "rel8 要写 short" } else { "带 short 的是 rel8" });
        }
        let dest = p.label(ssa)?;
        if form.conditional() {
            fall = p.next_block(ssa);
        }
        p.end_line()?;
        Ok(Self::build(flags, cond, dest, fall))
    }

    fn jump_asm_print(&self, ssa: &StaticSingleAssignment<'_>, pr: &AsmPrinter) -> Result<String, PrintError> {
        let form = Self::FORM;
        let short = if form.short { "short " } else { "" };
        Ok(match form.kind {
            Kind::Fallthrough => String::new(),
            Kind::Jmp => format!("jmp {short}{}", pr.label(self.dest())?),
            Kind::Jcc => {
                check_flags(ssa, self.flags(), form.op)?;
                format!("j{} {short}{}", CONDS[usize::from(self.cond() & 15)], pr.label(self.dest())?)
            }
            Kind::Jcxz(z) => {
                gpr_read(ssa, self.flags(), z, form.op)?;
                format!("{} {}", jcxz_name(z), pr.label(self.dest())?)
            }
            Kind::Xbegin => format!("xbegin {}", pr.label(self.dest())?),
        })
    }

    /// 字段换成按 Op/En 排的操作数
    fn jump_args(&self, ssa: &StaticSingleAssignment<'_>) -> Result<Args, PrintError> {
        let form = Self::FORM;
        if let Kind::Jcxz(z) = form.kind {
            gpr_read(ssa, self.flags(), z, form.op)?;
        }
        if form.kind == Kind::Jcc {
            check_flags(ssa, self.flags(), form.op)?;
            if self.cond() >= 16 {
                return Err(PrintError::new(format!("{}: 条件码 {} 超出 0..16", form.op, self.cond())));
            }
        }
        let falls = form.conditional().then_some(self.fall());
        Ok(Args { ops: vec![Arg::Rel(Rel::Block(self.dest()))], cc: self.cond(), falls, ..Args::default() })
    }

    /// 由解码结果建：目标块（位移相对指令末尾）、条件标志
    fn jump_from_sdm<'a>(d: Decoded, ssa: &mut StaticSingleAssignment<'_>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        let form = Self::FORM;
        let [Arg::Rel(Rel::Offset(rel))] = d.ops.as_slice() else { return p.err(format!("不是 {} 的编码", form.op)) };
        let (mut flags, mut cond, mut fall) = (ValueId::default(), 0, BlockId::default());
        match form.kind {
            Kind::Jcc => {
                cond = d.cc;
                let ty = Eflags.ty(ssa.cfg().interners());
                flags = p.read_reg(ssa, EFLAGS_UNIT, ty);
            }
            Kind::Jcxz(z) => {
                let g = Gpr::new(z, 1);
                let ty = g.ty(ssa.cfg().interners());
                flags = p.read_reg(ssa, g.unit(), ty);
            }
            _ => {}
        }
        let dest = p.target(ssa, d.len as i64 + rel)?;
        if form.conditional() {
            fall = p.target(ssa, d.len as i64)?;
        }
        Ok(Self::build(flags, cond, dest, fall))
    }
}

/// `j<cc>` 的全部助记符（含别名）
pub(super) const JCC_MNEMONICS: &[&str] = &[
    "jo", "jno", "jb", "jae", "je", "jne", "jbe", "ja", "js", "jns", "jp", "jnp", "jl", "jge", "jle", "jg", "jc", "jnae", "jnb", "jnc", "jz", "jnz",
    "jna", "jnbe", "jpe", "jpo", "jnge", "jnl", "jng", "jnle",
];

impl Form {
    pub(super) const fn conditional(&self) -> bool {
        matches!(self.kind, Kind::Jcc | Kind::Jcxz(_) | Kind::Xbegin)
    }

    /// 汇编里只有一种长度、不写 `short` 的
    pub(super) const fn fixed_len(&self) -> bool {
        matches!(self.kind, Kind::Jcxz(_) | Kind::Xbegin)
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
