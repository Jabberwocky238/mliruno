//! 双操作数算术 / 逻辑一族的共用实现：`add`、`or`、`adc`、`sbb`、`and`、`sub`、`xor`、`cmp`（/digit 0..7）与 `test`，
//! 各有五种操作数形式（各是一个 op）。不是 op。
//!
//! 编码写在各 op 的 `mcfmt`（Intel SDM 写法，见 `sdm.rs`），这里是汇编读写与字段 ↔ 操作数的转换：
//!
//! ```text
//! rr  add r/m, r     00+8d /r（8 位）01+8d /r        另一方向 02+8d / 03+8d（RM）
//! ri  add r, imm     83 /d ib、04+8d / 05+8d（al / eax 短形式）、80 /d ib、81 /d iw/id
//! rm  add r, [m]     02+8d / 03+8d /r
//! mr  add [m], r     00+8d / 01+8d /r
//! mi  add [m], imm   80 /d ib、83 /d ib、81 /d iw/id
//! test：rr / mr 84 / 85 /r，ri A8 / A9（短形式）、F6 / F7 /0，mi F6 / F7 /0
//! ```
//!
//! - 位宽取自结果寄存器的类型；`cmp` / `test` 与 mr / mi 形式没有结果寄存器，用属性 `size`（8 / 16 / 32 / 64）。
//! - 结果依次是目的寄存器（`cmp` / `test` 没有）、`!x86.eflags`；`adc` / `sbb` 另读一个 `!x86.eflags`。
//!   8 / 16 位写只改低位：被改的目的寄存器本来就要读入，读到的旧值即合并的来源。
//! - 立即数按位宽符号扩展存放；64 位须在 32 位有符号范围内。编码取最短的一行（同 llvm-mc），
//!   别的写法用属性 `enc` 记下第几行，机器码逐字节读回。
//! - 汇编打印立即数：8 位、64 位与 imm8 编码按有符号，其余按位宽的无符号（同 llvm-mc 反汇编）。
//! - IR 只有通用格式（寄存器在值的类型上）；内存操作数是基址、变址两个可选 operand 加属性 `addr`。

use alloc::format;
use alloc::string::String;
use alloc::vec;

use mlircontext::ValueId;

use super::common::{asm_gpr, asm_imm, asm_ptr, at_gpr, check_flags, gpr_read, name, phys};
use super::mem::{Mem, asm_disp_hint};
use super::reg::{EFLAGS_UNIT, Eflags, Gpr, Size};
use super::sdm::{Arg, Args, Decoded, EncVariant, ImmKind, Row, choose};
use crate::{AsmCursor, McCursor, ParseError, PrintError, SsaCfg};

/// 操作数形式
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Shape {
    RR,
    RI,
    RM,
    MR,
    MI,
}

/// 一族中的一个成员
#[derive(Debug, Clone, Copy)]
pub(super) struct Form {
    pub(super) op: &'static str,
    pub(super) mnemonic: &'static str,
    pub(super) shape: Shape,
    /// `adc` / `sbb`：读条件标志
    pub(super) carry: bool,
    /// `cmp` / `test`：不写寄存器
    pub(super) compare: bool,
}

/// 各成员共有的字段（不用的为默认值）
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct Fields {
    /// rr / ri / rm 的第一个（目的）寄存器
    pub(super) dst: ValueId,
    /// rr / mr 的源寄存器
    pub(super) src: ValueId,
    pub(super) mem: Mem,
    pub(super) imm: i64,
    /// `adc` / `sbb` 读的条件标志
    pub(super) flags: ValueId,
    /// 结果寄存器（`cmp` / `test` 与 mr / mi 没有）
    pub(super) rd: Gpr,
    /// 没有结果寄存器时的位宽
    pub(super) size: Size,
    /// 编码变体
    pub(super) enc: EncVariant,
}

impl Form {
    const fn has_rd(&self) -> bool {
        !self.compare && matches!(self.shape, Shape::RR | Shape::RI | Shape::RM)
    }

    const fn has_imm(&self) -> bool {
        matches!(self.shape, Shape::RI | Shape::MI)
    }

    fn width(&self, f: &Fields) -> Size {
        if self.has_rd() { f.rd.size } else { f.size }
    }

    /// 能带 `lock`：写内存（mr / mi，不是 `cmp` / `test`）
    const fn lockable(&self) -> bool {
        !self.compare && matches!(self.shape, Shape::MR | Shape::MI)
    }

    /// `lock` 的写法：编码时会取的那行（`rows` 里最短的）前面加 `F0` 的那行
    fn lock_variant(&self, f: &Fields, ssa: &SsaCfg<'_>, rows: &[Row]) -> Result<EncVariant, PrintError> {
        let a = self.args(f, ssa)?;
        let r = &rows[choose(rows, &a, self.op)?];
        rows.iter()
            .position(|x| x.prefix.first() == Some(&0xF0) && Row { prefix: x.prefix[1..].to_vec(), ..x.clone() } == *r)
            .and_then(|k| u8::try_from(k + 1).ok())
            .map(EncVariant)
            .ok_or_else(|| PrintError::new(format!("{}: 没有 lock 的写法", self.op)))
    }

    pub(super) fn asm_parse<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>, rows: &[Row]) -> Result<Fields, ParseError> {
        let disp = asm_disp_hint(p);
        let mut w = p.word()?;
        // `lock add [m], r`：只用于写内存的形式，编码取带 `F0` 的行（记成 `enc`）
        let lock = w == "lock";
        if lock {
            if !self.lockable() {
                return p.err(format!("{} 的这种形式不能带 lock", self.mnemonic));
            }
            w = p.word()?;
        }
        if w != self.mnemonic {
            return p.err(format!("不是 {}", self.mnemonic));
        }
        let mut f = Fields::default();
        let size = match self.shape {
            Shape::RR | Shape::RI | Shape::RM => {
                if !at_gpr(p) {
                    return p.err("应为寄存器");
                }
                let d = asm_gpr(p)?;
                p.expect(",")?;
                match self.shape {
                    Shape::RR => {
                        if !at_gpr(p) {
                            return p.err("应为寄存器");
                        }
                        let s = asm_gpr(p)?;
                        if s.size != d.size {
                            return p.err("寄存器位宽不一致");
                        }
                        f.src = p.read_reg(ssa, s.unit(), s.into());
                    }
                    Shape::RI => {
                        if at_gpr(p) || p.eat("[") {
                            return p.err("应为立即数");
                        }
                        f.imm = asm_imm(p, d.size)?;
                    }
                    _ => {
                        p.ws();
                        let save = p.pos();
                        if !p.eat("[") {
                            let sz = asm_ptr(p)?;
                            if sz != d.size {
                                return p.err("内存宽度与寄存器不一致");
                            }
                        } else {
                            p.reset(save);
                        }
                        f.mem = Mem::asm_parse(ssa, p, disp)?;
                    }
                }
                f.dst = p.read_reg(ssa, d.unit(), d.into());
                if self.has_rd() {
                    f.rd = d;
                }
                d.size
            }
            Shape::MR | Shape::MI => {
                p.ws();
                let save = p.pos();
                let ptr = if p.eat("[") {
                    p.reset(save);
                    None
                } else {
                    Some(asm_ptr(p)?)
                };
                f.mem = Mem::asm_parse(ssa, p, disp)?;
                p.expect(",")?;
                if self.shape == Shape::MR {
                    if !at_gpr(p) {
                        return p.err("应为寄存器");
                    }
                    let s = asm_gpr(p)?;
                    if ptr.is_some_and(|z| z != s.size) {
                        return p.err("内存宽度与寄存器不一致");
                    }
                    f.src = p.read_reg(ssa, s.unit(), s.into());
                    s.size
                } else {
                    let Some(z) = ptr else { return p.err("立即数写内存要写宽度（如 qword ptr）") };
                    if at_gpr(p) {
                        return p.err("应为立即数");
                    }
                    f.imm = asm_imm(p, z)?;
                    z
                }
            }
        };
        if size == Size::Q && self.has_imm() && i32::try_from(f.imm).is_err() {
            return p.err("64 位操作的立即数须在 32 位有符号范围内");
        }
        p.end_line()?;
        if !self.has_rd() {
            f.size = size;
        }
        if self.carry {
            f.flags = p.read_reg(ssa, EFLAGS_UNIT, Eflags.into());
        }
        if lock {
            f.enc = self.lock_variant(&f, ssa, rows).map_or_else(|e| p.err(String::from(e.message())), Ok)?;
        }
        if self.has_rd() {
            p.def_reg(Some(f.rd.unit()));
        }
        p.def_reg(Some(EFLAGS_UNIT));
        Ok(f)
    }

    /// 汇编里立即数的写法
    fn imm_text(size: Size, imm: i64, kind: ImmKind) -> String {
        if size == Size::B || size == Size::Q || kind == ImmKind::Ib { format!("{}", size.signed(imm)) } else { format!("{}", size.unsigned(imm)) }
    }

    pub(super) fn asm_print(&self, f: &Fields, ssa: &SsaCfg<'_>, rows: &[Row]) -> Result<String, PrintError> {
        let a = self.args(f, ssa)?;
        let size = self.width(f);
        let r = &rows[choose(rows, &a, self.op)?];
        let kind = r.imm;
        let lock = if r.prefix.first() == Some(&0xF0) { "lock " } else { "" };
        let reg = |x: &Arg| match x {
            Arg::Reg(n) => name(Gpr::new(size, *n), self.op),
            _ => Err(PrintError::new(format!("{}: 应为寄存器", self.op))),
        };
        let mem = || f.mem.asm_print(ssa, self.op);
        let ops = match self.shape {
            Shape::RR => format!("{}, {}", reg(&a.ops[0])?, reg(&a.ops[1])?),
            Shape::RI => format!("{}, {}", reg(&a.ops[0])?, Self::imm_text(size, f.imm, kind)),
            Shape::RM => format!("{}, {} {}", reg(&a.ops[0])?, size.ptr(), mem()?),
            Shape::MR => format!("{} {}, {}", size.ptr(), mem()?, reg(&a.ops[1])?),
            Shape::MI => format!("{} {}, {}", size.ptr(), mem()?, Self::imm_text(size, f.imm, kind)),
        };
        Ok(format!("{lock}{} {ops}", self.mnemonic))
    }

    /// 字段换成按 Op/En 排的操作数（汇编里的顺序）
    pub(super) fn args(&self, f: &Fields, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let size = self.width(f);
        if self.carry {
            check_flags(ssa, f.flags, self.op)?;
        }
        let rd = |v: ValueId| gpr_read(ssa, v, size, self.op).and_then(|g| phys(g, self.op)).map(Arg::Reg);
        let mem = || f.mem.phys(ssa, self.op).map(Arg::Mem);
        let ops = match self.shape {
            Shape::RR => vec![rd(f.dst)?, rd(f.src)?],
            Shape::RI => vec![rd(f.dst)?, Arg::Imm(f.imm)],
            Shape::RM => vec![rd(f.dst)?, mem()?],
            Shape::MR => vec![mem()?, rd(f.src)?],
            Shape::MI => vec![mem()?, Arg::Imm(f.imm)],
        };
        if self.has_rd() && ops.first().is_some_and(|d| *d != Arg::Reg(f.rd.num.unwrap_or(u8::MAX))) {
            return Err(PrintError::new(format!("{}: 结果须写回第一个操作数的寄存器", self.op)));
        }
        if self.has_imm() && (f.imm != size.signed(f.imm) || (size == Size::Q && i32::try_from(f.imm).is_err())) {
            return Err(PrintError::new(format!("{}: 立即数超出位宽", self.op)));
        }
        Ok(Args { size: size.bits() as u8, ops, row: f.enc.row(), ..Args::default() })
    }

    /// 由解码结果建字段：读寄存器、登记写入
    pub(super) fn from_sdm<'a>(&self, d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Fields, ParseError> {
        let Some(size) = Size::from_bits(i64::from(d.size)) else { return p.err(format!("{}：位宽不对", self.op)) };
        let mut f = Fields { enc: EncVariant::of(&d), ..Fields::default() };
        let read = |ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>, n: u8| {
            let g = Gpr::new(size, n);
            p.read_reg(ssa, g.unit(), g.into())
        };
        let dst = match (self.shape, d.ops.as_slice()) {
            (Shape::RR, [Arg::Reg(a), Arg::Reg(b)]) => {
                f.dst = read(ssa, p, *a);
                f.src = read(ssa, p, *b);
                *a
            }
            (Shape::RI, [Arg::Reg(a), Arg::Imm(v)]) => {
                f.imm = *v;
                f.dst = read(ssa, p, *a);
                *a
            }
            (Shape::RM, [Arg::Reg(a), Arg::Mem(m)]) => {
                f.mem = Mem::read(ssa, p, m.clone());
                f.dst = read(ssa, p, *a);
                *a
            }
            (Shape::MR, [Arg::Mem(m), Arg::Reg(b)]) => {
                f.mem = Mem::read(ssa, p, m.clone());
                f.src = read(ssa, p, *b);
                0
            }
            (Shape::MI, [Arg::Mem(m), Arg::Imm(v)]) => {
                f.imm = *v;
                f.mem = Mem::read(ssa, p, m.clone());
                0
            }
            _ => return p.err(format!("不是 {} 的编码", self.op)),
        };
        if self.carry {
            f.flags = p.read_reg(ssa, EFLAGS_UNIT, Eflags.into());
        }
        if self.has_rd() {
            f.rd = Gpr::new(size, dst);
            p.def_reg(Some(f.rd.unit()));
        } else {
            f.size = size;
        }
        p.def_reg(Some(EFLAGS_UNIT));
        Ok(f)
    }
}
