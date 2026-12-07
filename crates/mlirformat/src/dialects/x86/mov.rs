//! 传送一族的共用实现：`mov` 的五种操作数形式（各是一个 op）与 `lea`。不是 op。
//!
//! 编码写在各 op 的 `mcfmt`（Intel SDM 写法，见 `sdm.rs`），这里是汇编读写与字段 ↔ 操作数的转换：
//!
//! ```text
//! rr   mov r/m, r    88 / 89 /r            另一方向 8A / 8B /r（RM）
//! ri   mov r, imm    B0+rb ib、B8+rw iw、B8+rd id、REX.W B8+ro io（movabs）；C6 / C7 /0（MI）
//! rm   mov r, [m]    8A / 8B /r
//! mr   mov [m], r    88 / 89 /r
//! mi   mov [m], imm  C6 /0 ib、C7 /0 iw/id
//! lea  lea r, [m]    8D /r（32 / 64 位）
//! ```
//!
//! - 位宽取自结果寄存器的类型；mr / mi 没有结果，用属性 `size`。不改条件标志。
//! - 写 8 / 16 位只改低位：rr / ri / rm 另读目的寄存器的旧值（可选 operand `old`），结果即新旧合并（SPEC 6.9 x86 预定）。
//! - ri 的编码取最短的一行（同 llvm-mc）：64 位放得进 32 位有符号数时 `C7 /0`，否则 `movabs`（汇编打印 `movabs`）；
//!   别的写法用属性 `enc` 记下第几行。
//! - IR 只有通用格式（寄存器在值的类型上）；内存操作数是基址、变址两个可选 operand 加属性 `addr`。

use alloc::format;
use alloc::string::String;
use alloc::vec;

use mlircontext::ValueId;

use super::common::{asm_gpr, asm_imm, asm_ptr, at_gpr, gpr_read, name, phys};
use super::mem::{Mem, asm_disp_hint};
use super::reg::{Gpr, Size};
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
    Lea,
}

/// 一族中的一个成员
#[derive(Debug, Clone, Copy)]
pub(super) struct Form {
    pub(super) op: &'static str,
    pub(super) shape: Shape,
}

/// 各成员共有的字段（不用的为默认值）
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct Fields {
    /// rr / mr 的源寄存器
    pub(super) src: ValueId,
    /// 8 / 16 位写时目的寄存器的旧值
    pub(super) old: Option<ValueId>,
    pub(super) mem: Mem,
    pub(super) imm: i64,
    /// 结果寄存器（mr / mi 没有）
    pub(super) rd: Gpr,
    /// mr / mi 的位宽
    pub(super) size: Size,
    /// 编码变体
    pub(super) enc: EncVariant,
}

impl Form {
    const fn has_rd(&self) -> bool {
        !matches!(self.shape, Shape::MR | Shape::MI)
    }

    const fn has_imm(&self) -> bool {
        matches!(self.shape, Shape::RI | Shape::MI)
    }

    /// 写 8 / 16 位时要读旧值
    const fn merges(&self) -> bool {
        matches!(self.shape, Shape::RR | Shape::RI | Shape::RM)
    }

    pub(super) const fn mnemonic(&self) -> &'static str {
        if matches!(self.shape, Shape::Lea) { "lea" } else { "mov" }
    }

    fn width(&self, f: &Fields) -> Size {
        if self.has_rd() { f.rd.size } else { f.size }
    }

    /// ri 写 `imm` 到 `size` 位寄存器时编码取的行（寄存器编号不影响长度，按 0 算）
    fn canonical_row(rows: &[Row], size: Size, imm: i64) -> Option<usize> {
        let a = Args { size: size.bits() as u8, ops: vec![Arg::Reg(0), Arg::Imm(imm)], ..Args::default() };
        choose(rows, &a, "x86.mov_ri").ok()
    }

    fn check(&self, f: &Fields) -> Result<(), String> {
        let w = self.width(f);
        if self.merges() && f.old.is_some() != w.partial() {
            return Err(String::from("8 / 16 位写要读入旧值，32 / 64 位不读"));
        }
        if self.shape == Shape::Lea && w < Size::D {
            return Err(String::from("lea 只做 32 / 64 位"));
        }
        if self.has_imm() && f.imm != w.signed(f.imm) {
            return Err(format!("立即数 {} 超出 {} 位", f.imm, w.bits()));
        }
        if self.shape == Shape::MI && w == Size::Q && i32::try_from(f.imm).is_err() {
            return Err(String::from("写内存的 64 位立即数须在 32 位有符号范围内"));
        }
        Ok(())
    }

    pub(super) fn asm_parse<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>, rows: &[Row]) -> Result<Fields, ParseError> {
        let disp = asm_disp_hint(p);
        let m = p.word()?;
        let movabs = m == "movabs";
        if m != self.mnemonic() && !(movabs && self.shape == Shape::RI) {
            return p.err(format!("不是 {}", self.mnemonic()));
        }
        let mut f = Fields::default();
        let mut dst = None;
        let mut movabs_row = None;
        match self.shape {
            Shape::RR | Shape::RI | Shape::RM | Shape::Lea => {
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
                        if movabs {
                            if d.size != Size::Q {
                                return p.err("movabs 只用于 64 位寄存器");
                            }
                            movabs_row = rows.iter().position(|r| r.imm == ImmKind::Io);
                        }
                    }
                    Shape::Lea => f.mem = Mem::asm_parse(ssa, p, disp)?,
                    _ => {
                        p.ws();
                        let save = p.pos();
                        if p.eat("[") {
                            p.reset(save);
                        } else if asm_ptr(p)? != d.size {
                            return p.err("内存宽度与寄存器不一致");
                        }
                        f.mem = Mem::asm_parse(ssa, p, disp)?;
                    }
                }
                dst = Some(d);
                f.rd = d;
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
                    f.size = s.size;
                } else {
                    let Some(z) = ptr else { return p.err("立即数写内存要写宽度（如 qword ptr）") };
                    if at_gpr(p) {
                        return p.err("应为立即数");
                    }
                    f.imm = asm_imm(p, z)?;
                    f.size = z;
                }
            }
        }
        p.end_line()?;
        if let Some(d) = dst
            && self.merges()
            && d.size.partial()
        {
            f.old = Some(p.read_reg(ssa, d.unit(), d.into()));
        }
        if let Err(e) = self.check(&f) {
            return p.err(e);
        }
        // `movabs` 写的是 10 字节的那行：不是最短时记下
        if let Some(i) = movabs_row {
            let canonical = Self::canonical_row(rows, f.rd.size, f.imm);
            if canonical != Some(i) {
                f.enc = EncVariant(u8::try_from(i + 1).unwrap_or(0));
            }
        }
        if let Some(d) = dst {
            p.def_reg(Some(d.unit()));
        }
        Ok(f)
    }

    pub(super) fn asm_print(&self, f: &Fields, ssa: &SsaCfg<'_>, rows: &[Row]) -> Result<String, PrintError> {
        let a = self.args(f, ssa)?;
        let size = self.width(f);
        let reg = |x: &Arg| match x {
            Arg::Reg(n) => name(Gpr::new(size, *n), self.op),
            _ => Err(PrintError::new(format!("{}: 应为寄存器", self.op))),
        };
        let mem = || f.mem.asm_print(ssa, self.op);
        let imm = |v: i64| if size == Size::B || size == Size::Q { format!("{}", size.signed(v)) } else { format!("{}", size.unsigned(v)) };
        Ok(match self.shape {
            Shape::RR => format!("mov {}, {}", reg(&a.ops[0])?, reg(&a.ops[1])?),
            Shape::RI if rows[choose(rows, &a, self.op)?].imm == ImmKind::Io => format!("movabs {}, {}", reg(&a.ops[0])?, imm(f.imm)),
            Shape::RI => format!("mov {}, {}", reg(&a.ops[0])?, imm(f.imm)),
            Shape::RM => format!("mov {}, {} {}", reg(&a.ops[0])?, size.ptr(), mem()?),
            Shape::MR => format!("mov {} {}, {}", size.ptr(), mem()?, reg(&a.ops[1])?),
            Shape::MI => format!("mov {} {}, {}", size.ptr(), mem()?, imm(f.imm)),
            Shape::Lea => format!("lea {}, {}", reg(&a.ops[0])?, mem()?),
        })
    }

    /// 字段换成按 Op/En 排的操作数（汇编里的顺序）
    pub(super) fn args(&self, f: &Fields, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        self.check(f).map_err(|e| PrintError::new(format!("{}: {e}", self.op)))?;
        let size = self.width(f);
        if let Some(o) = f.old
            && gpr_read(ssa, o, size, self.op)?.num != f.rd.num
        {
            return Err(PrintError::new(format!("{}: 旧值须来自目的寄存器", self.op)));
        }
        let rd = || phys(f.rd, self.op).map(Arg::Reg);
        let src = || gpr_read(ssa, f.src, size, self.op).and_then(|g| phys(g, self.op)).map(Arg::Reg);
        let mem = || f.mem.phys(ssa, self.op).map(Arg::Mem);
        let ops = match self.shape {
            Shape::RR => vec![rd()?, src()?],
            Shape::RI => vec![rd()?, Arg::Imm(f.imm)],
            Shape::RM | Shape::Lea => vec![rd()?, mem()?],
            Shape::MR => vec![mem()?, src()?],
            Shape::MI => vec![mem()?, Arg::Imm(f.imm)],
        };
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
                f.src = read(ssa, p, *b);
                Some(*a)
            }
            (Shape::RI, [Arg::Reg(a), Arg::Imm(v)]) => {
                f.imm = *v;
                Some(*a)
            }
            (Shape::RM | Shape::Lea, [Arg::Reg(a), Arg::Mem(m)]) => {
                f.mem = Mem::read(ssa, p, m.clone());
                Some(*a)
            }
            (Shape::MR, [Arg::Mem(m), Arg::Reg(b)]) => {
                f.mem = Mem::read(ssa, p, m.clone());
                f.src = read(ssa, p, *b);
                None
            }
            (Shape::MI, [Arg::Mem(m), Arg::Imm(v)]) => {
                f.imm = *v;
                f.mem = Mem::read(ssa, p, m.clone());
                None
            }
            _ => return p.err(format!("不是 {} 的编码", self.op)),
        };
        match dst {
            Some(n) => {
                f.rd = Gpr::new(size, n);
                if self.merges() && size.partial() {
                    f.old = Some(read(ssa, p, n));
                }
                p.def_reg(Some(f.rd.unit()));
            }
            None => f.size = size,
        }
        Ok(f)
    }
}
