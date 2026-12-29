//! 传送一族的共用实现：`mov` 的五种操作数形式（各是一个 op）。不是 op。
//!
//! 编码写在各 op 的 `mcfmt`（Intel SDM 写法，见 `sdm.rs`），这里是汇编读写与字段 ↔ 操作数的转换（[`MovInsn`] 的缺省方法）：
//!
//! ```text
//! rr   mov r/m, r    88 / 89 /r            另一方向 8A / 8B /r（RM）
//! ri   mov r, imm    B0+rb ib、B8+rw iw、B8+rd id、REX.W B8+ro io（movabs）；C6 / C7 /0（MI）
//! rm   mov r, [m]    8A / 8B /r
//! mr   mov [m], r    88 / 89 /r
//! mi   mov [m], imm  C6 /0 ib、C7 /0 iw/id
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

use mlircontext::{Op, StaticSingleAssignment, ValueId};

use super::common::{asm_gpr, asm_imm, asm_ptr, at_gpr, gpr_read, name, phys};
use super::mem::{Mem, asm_disp_hint};
use super::reg::{Gpr, Size};
use super::sdm::{Arg, Args, Decoded, EncVariant, ImmKind, Row, choose};
use crate::{AsmCursor, McCursor, ParseError, PrintError, Reg};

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
    pub(super) shape: Shape,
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

    /// 操作位宽：有结果的取结果寄存器，mr / mi 取属性 `size`
    const fn width(&self, rd: Gpr, size: Size) -> Size {
        if self.has_rd() { rd.size } else { size }
    }

    /// ri 写 `imm` 到 `size` 位寄存器时编码取的行（寄存器编号不影响长度，按 0 算）
    fn canonical_row(rows: &[Row], size: Size, imm: i64) -> Option<usize> {
        let a = Args { size: size.bits() as u8, ops: vec![Arg::Reg(0), Arg::Imm(imm)], ..Args::default() };
        choose(rows, &a, "x86.mov_ri").ok()
    }

    /// 宽度 `w`、读不读旧值、立即数合不合这一形式
    fn check(&self, w: Size, has_old: bool, imm: i64) -> Result<(), String> {
        if self.merges() && has_old != w.partial() {
            return Err(String::from("8 / 16 位写要读入旧值，32 / 64 位不读"));
        }
        if self.has_imm() && imm != w.signed(imm) {
            return Err(format!("立即数 {} 超出 {} 位", imm, w.bits()));
        }
        if self.shape == Shape::MI && w == Size::Q && i32::try_from(imm).is_err() {
            return Err(String::from("写内存的 64 位立即数须在 32 位有符号范围内"));
        }
        Ok(())
    }
}

/// 传送一族的 op：公共读写用到的字段访问器与构造。各 op 自己实现，读的就是它的字段（没有的用缺省）
pub(super) trait MovInsn: Op + Default {
    /// 这个成员的形式
    const FORM: Form;

    /// rr / mr 的源寄存器
    fn src(&self) -> ValueId {
        ValueId::default()
    }

    /// 8 / 16 位写时目的寄存器的旧值
    fn old(&self) -> Option<ValueId> {
        None
    }

    /// rm / mr / mi 的内存操作数
    fn mem(&self) -> Mem {
        Mem::default()
    }

    fn imm(&self) -> i64 {
        0
    }

    /// 结果寄存器（mr / mi 没有）
    fn rd(&self) -> Gpr {
        Gpr::default()
    }

    /// mr / mi 的位宽
    fn size(&self) -> Size {
        Size::default()
    }

    fn enc(&self) -> EncVariant;

    /// 读到的各项建成 op（不用的为缺省值）
    #[allow(clippy::too_many_arguments, reason = "一族各形式的字段并集，各 op 只取自己的")]
    fn build(src: ValueId, old: Option<ValueId>, mem: Mem, imm: i64, rd: Gpr, size: Size, enc: EncVariant) -> Self;

    fn mov_asm_parse<'a>(ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>, rows: &[Row]) -> Result<Self, ParseError> {
        let form = Self::FORM;
        let disp = asm_disp_hint(p);
        let m = p.word()?;
        let movabs = m == "movabs";
        if m != "mov" && !(movabs && form.shape == Shape::RI) {
            return p.err("不是 mov");
        }
        let (mut src, mut old, mut mem, mut imm, mut rd, mut size, mut enc) = (ValueId::default(), None, Mem::default(), 0, Gpr::default(), Size::default(), EncVariant::default());
        let mut dst = None;
        let mut movabs_row = None;
        match form.shape {
            Shape::RR | Shape::RI | Shape::RM => {
                if !at_gpr(p) {
                    return p.err("应为寄存器");
                }
                let d = asm_gpr(p)?;
                p.expect(",")?;
                match form.shape {
                    Shape::RR => {
                        if !at_gpr(p) {
                            return p.err("应为寄存器");
                        }
                        let s = asm_gpr(p)?;
                        if s.size != d.size {
                            return p.err("寄存器位宽不一致");
                        }
                        let ty = s.ty(ssa.cfg().interners());
                        src = p.read_reg(ssa, s.unit(), ty);
                    }
                    Shape::RI => {
                        if at_gpr(p) || p.eat("[") {
                            return p.err("应为立即数");
                        }
                        imm = asm_imm(p, d.size)?;
                        if movabs {
                            if d.size != Size::Q {
                                return p.err("movabs 只用于 64 位寄存器");
                            }
                            movabs_row = rows.iter().position(|r| r.imm == ImmKind::Io);
                        }
                    }
                    _ => {
                        p.ws();
                        let save = p.pos();
                        if p.eat("[") {
                            p.reset(save);
                        } else if asm_ptr(p)? != d.size {
                            return p.err("内存宽度与寄存器不一致");
                        }
                        mem = Mem::asm_parse(ssa, p, disp)?;
                    }
                }
                dst = Some(d);
                rd = d;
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
                mem = Mem::asm_parse(ssa, p, disp)?;
                p.expect(",")?;
                if form.shape == Shape::MR {
                    if !at_gpr(p) {
                        return p.err("应为寄存器");
                    }
                    let s = asm_gpr(p)?;
                    if ptr.is_some_and(|z| z != s.size) {
                        return p.err("内存宽度与寄存器不一致");
                    }
                    let ty = s.ty(ssa.cfg().interners());
                    src = p.read_reg(ssa, s.unit(), ty);
                    size = s.size;
                } else {
                    let Some(z) = ptr else { return p.err("立即数写内存要写宽度（如 qword ptr）") };
                    if at_gpr(p) {
                        return p.err("应为立即数");
                    }
                    imm = asm_imm(p, z)?;
                    size = z;
                }
            }
        }
        p.end_line()?;
        if let Some(d) = dst
            && form.merges()
            && d.size.partial()
        {
            let ty = d.ty(ssa.cfg().interners());
            old = Some(p.read_reg(ssa, d.unit(), ty));
        }
        if let Err(e) = form.check(form.width(rd, size), old.is_some(), imm) {
            return p.err(e);
        }
        // `movabs` 写的是 10 字节的那行：不是最短时记下
        if let Some(i) = movabs_row {
            let canonical = Form::canonical_row(rows, rd.size, imm);
            if canonical != Some(i) {
                enc = EncVariant(u8::try_from(i + 1).unwrap_or(0));
            }
        }
        if let Some(d) = dst {
            p.def_reg(Some(d.unit()));
        }
        Ok(Self::build(src, old, mem, imm, rd, size, enc))
    }

    fn mov_asm_print(&self, ssa: &StaticSingleAssignment<'_>, rows: &[Row]) -> Result<String, PrintError> {
        let form = Self::FORM;
        let a = self.mov_args(ssa)?;
        let size = form.width(self.rd(), self.size());
        let reg = |x: &Arg| match x {
            Arg::Reg(n) => name(Gpr::new(size, *n), form.op),
            _ => Err(PrintError::new(format!("{}: 应为寄存器", form.op))),
        };
        let mem = || self.mem().asm_print(ssa, form.op);
        let imm = |v: i64| if size == Size::B || size == Size::Q { format!("{}", size.signed(v)) } else { format!("{}", size.unsigned(v)) };
        Ok(match form.shape {
            Shape::RR => format!("mov {}, {}", reg(&a.ops[0])?, reg(&a.ops[1])?),
            Shape::RI if rows[choose(rows, &a, form.op)?].imm == ImmKind::Io => format!("movabs {}, {}", reg(&a.ops[0])?, imm(self.imm())),
            Shape::RI => format!("mov {}, {}", reg(&a.ops[0])?, imm(self.imm())),
            Shape::RM => format!("mov {}, {} {}", reg(&a.ops[0])?, size.ptr(), mem()?),
            Shape::MR => format!("mov {} {}, {}", size.ptr(), mem()?, reg(&a.ops[1])?),
            Shape::MI => format!("mov {} {}, {}", size.ptr(), mem()?, imm(self.imm())),
        })
    }

    /// 字段换成按 Op/En 排的操作数（汇编里的顺序）
    fn mov_args(&self, ssa: &StaticSingleAssignment<'_>) -> Result<Args, PrintError> {
        let form = Self::FORM;
        let size = form.width(self.rd(), self.size());
        form.check(size, self.old().is_some(), self.imm()).map_err(|e| PrintError::new(format!("{}: {e}", form.op)))?;
        if let Some(o) = self.old()
            && gpr_read(ssa, o, size, form.op)?.num != self.rd().num
        {
            return Err(PrintError::new(format!("{}: 旧值须来自目的寄存器", form.op)));
        }
        let rd = || phys(self.rd(), form.op).map(Arg::Reg);
        let src = || gpr_read(ssa, self.src(), size, form.op).and_then(|g| phys(g, form.op)).map(Arg::Reg);
        let mem = || self.mem().phys(ssa, form.op).map(Arg::Mem);
        let ops = match form.shape {
            Shape::RR => vec![rd()?, src()?],
            Shape::RI => vec![rd()?, Arg::Imm(self.imm())],
            Shape::RM => vec![rd()?, mem()?],
            Shape::MR => vec![mem()?, src()?],
            Shape::MI => vec![mem()?, Arg::Imm(self.imm())],
        };
        Ok(Args { size: size.bits() as u8, ops, row: self.enc().row(), ..Args::default() })
    }

    /// 由解码结果建：读寄存器、登记写入
    fn mov_from_sdm<'a>(d: Decoded, ssa: &mut StaticSingleAssignment<'_>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        let form = Self::FORM;
        let Some(width) = Size::from_bits(i64::from(d.size)) else { return p.err(format!("{}：位宽不对", form.op)) };
        let enc = EncVariant::of(&d);
        let (mut src, mut old, mut mem, mut imm, mut rd, mut size) = (ValueId::default(), None, Mem::default(), 0, Gpr::default(), Size::default());
        let read = |ssa: &mut StaticSingleAssignment<'_>, p: &mut McCursor<'_>, n: u8| {
            let g = Gpr::new(width, n);
            let ty = g.ty(ssa.cfg().interners());
            p.read_reg(ssa, g.unit(), ty)
        };
        let dst = match (form.shape, d.ops.as_slice()) {
            (Shape::RR, [Arg::Reg(a), Arg::Reg(b)]) => {
                src = read(ssa, p, *b);
                Some(*a)
            }
            (Shape::RI, [Arg::Reg(a), Arg::Imm(v)]) => {
                imm = *v;
                Some(*a)
            }
            (Shape::RM, [Arg::Reg(a), Arg::Mem(m)]) => {
                mem = Mem::read(ssa, p, m.clone());
                Some(*a)
            }
            (Shape::MR, [Arg::Mem(m), Arg::Reg(b)]) => {
                mem = Mem::read(ssa, p, m.clone());
                src = read(ssa, p, *b);
                None
            }
            (Shape::MI, [Arg::Mem(m), Arg::Imm(v)]) => {
                imm = *v;
                mem = Mem::read(ssa, p, m.clone());
                None
            }
            _ => return p.err(format!("不是 {} 的编码", form.op)),
        };
        match dst {
            Some(n) => {
                rd = Gpr::new(width, n);
                if form.merges() && width.partial() {
                    old = Some(read(ssa, p, n));
                }
                p.def_reg(Some(rd.unit()));
            }
            None => size = width,
        }
        Ok(Self::build(src, old, mem, imm, rd, size, enc))
    }
}
