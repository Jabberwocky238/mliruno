//! 双操作数算术 / 逻辑一族的共用实现：`add`、`or`、`adc`、`sbb`、`and`、`sub`、`xor`、`cmp`（/digit 0..7）与 `test`，
//! 各有五种操作数形式（各是一个 op）。不是 op。
//!
//! ```text
//! rr  add r/m, r     00+8d /r（8 位）01+8d /r        另一方向 02+8d / 03+8d（属性 enc = 1）
//! ri  add r, imm     83 /d ib、04+8d / 05+8d（al / eax 短形式）、80 /d ib、81 /d iz
//! rm  add r, [m]     02+8d / 03+8d /r
//! mr  add [m], r     00+8d / 01+8d /r
//! mi  add [m], imm   80 /d ib、83 /d ib、81 /d iz
//! test：rr / mr 84 / 85 /r，ri A8 / A9（短形式）、F6 / F7 /0，mi F6 / F7 /0
//! ```
//!
//! - 位宽取自结果寄存器的类型；`cmp` / `test` 与 mr / mi 形式没有结果寄存器，用属性 `size`（8 / 16 / 32 / 64）。
//! - 结果依次是目的寄存器（`cmp` / `test` 没有）、`!x86.eflags`；`adc` / `sbb` 另读一个 `!x86.eflags`（最后一个 operand）。
//!   8 / 16 位写只改低位：被改的目的寄存器本来就要读入，读到的旧值即合并的来源。
//! - 立即数按位宽符号扩展存放；64 位须在 32 位有符号范围内。编码按值取最短（同 llvm-mc）；
//!   别的编码（`83` 与 `81`、短形式与 ModRM 形式、rr 的方向）用属性 `enc` 记下，机器码逐字节读回。
//! - 汇编打印立即数：8 位、64 位与 imm8 编码按有符号，其余按位宽的无符号（同 llvm-mc 反汇编）。
//! - IR 文字：rr ` %a, %b : !x86.r64<0>, !x86.r64<1> -> !x86.r64<0>, !x86.eflags`；
//!   ri ` %a [imm = 5] : ..`；rm ` %a, [%b + 8] : ..`；mr ` [%b + 8], %a [size = 64] : ..`；mi ` [%b] [size = 32, imm = 1] : ..`

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Operation, OperationState, Type, ValueId};

use super::common::{IrParts, Item, Slot, asm_gpr, asm_imm, asm_ptr, at_gpr, check_flags, flags_result, gpr_read, gpr_result, int, int_attr, ir_parse, ir_print, name, opt_int_attr, phys};
use super::enc::{Enc, Imm, Rm, imm as read_imm, modrm, patterns, prefix, sized};
use super::mem::Mem;
use super::reg::{EFLAGS_UNIT, Eflags, Gpr, Size};
use crate::{AsmCursor, Cursor, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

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
    /// /digit（`test` 不用）
    pub(super) digit: u8,
    pub(super) shape: Shape,
    /// `adc` / `sbb`：读条件标志
    pub(super) carry: bool,
    /// `cmp` / `test`：不写寄存器
    pub(super) compare: bool,
    /// `test`：opcode 另一套
    pub(super) test: bool,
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
    /// 编码变体：0 最短（规范）；rr 1 为反方向；ri / mi 1 为 imm8（83），2 为完整立即数（80 / 81 / F6 / F7），3 为短形式
    pub(super) enc: u8,
}

/// `enc`：imm8 形式
const IMM8: u8 = 1;
/// `enc`：完整立即数的 ModRM 形式
const FULL: u8 = 2;
/// `enc`：al / eax 短形式
const ACC: u8 = 3;

/// 编码层面的一条指令：寄存器已换成物理编号
#[derive(Debug, Clone, PartialEq, Eq)]
struct Phys {
    size: Size,
    /// rr / ri / rm：目的；mr：源
    reg: u8,
    /// rr：源；rm / mr / mi：内存
    rm: Rm,
    imm: i64,
    enc: u8,
}

impl Form {
    const fn has_rd(&self) -> bool {
        !self.compare && matches!(self.shape, Shape::RR | Shape::RI | Shape::RM)
    }

    const fn has_imm(&self) -> bool {
        matches!(self.shape, Shape::RI | Shape::MI)
    }

    /// （8 位，其余）的 opcode：rr / mr 方向
    const fn op_mr(&self) -> (u8, u8) {
        if self.test { (0x84, 0x85) } else { (self.digit * 8, self.digit * 8 + 1) }
    }

    /// rr 反方向 / rm
    const fn op_rm(&self) -> (u8, u8) {
        (self.digit * 8 + 2, self.digit * 8 + 3)
    }

    /// 短形式（al / eax）
    const fn op_acc(&self) -> (u8, u8) {
        if self.test { (0xA8, 0xA9) } else { (self.digit * 8 + 4, self.digit * 8 + 5) }
    }

    /// 完整立即数的 ModRM 形式与它的 /digit
    const fn op_full(&self) -> (u8, u8, u8) {
        if self.test { (0xF6, 0xF7, 0) } else { (0x80, 0x81, self.digit) }
    }

    /// 机器码读入的模式
    pub(super) const fn patterns(&self) -> [(u64, u64); 20] {
        let mut out = [(0u64, 0u64); 20];
        let (b, w) = self.op_mr();
        let (rb, rw) = self.op_rm();
        let (ab, aw) = self.op_acc();
        let (fb, fw, fd) = self.op_full();
        let groups: [[(u64, u64); 4]; 5] = match self.shape {
            Shape::RR => {
                let a = patterns(&[b], true, Some(true), None);
                let c = patterns(&[w], false, Some(true), None);
                if self.test {
                    [a, c, a, c, a]
                } else {
                    [a, c, patterns(&[rb], true, Some(true), None), patterns(&[rw], false, Some(true), None), a]
                }
            }
            Shape::RI => {
                let a = patterns(&[ab], true, None, None);
                let c = patterns(&[aw], false, None, None);
                let d = patterns(&[fb], true, Some(true), Some(fd));
                let e = patterns(&[fw], false, Some(true), Some(fd));
                if self.test { [a, c, d, e, a] } else { [a, c, d, e, patterns(&[0x83], false, Some(true), Some(self.digit))] }
            }
            Shape::RM => {
                let a = patterns(&[rb], true, None, None);
                let c = patterns(&[rw], false, None, None);
                [a, c, a, c, a]
            }
            Shape::MR => {
                let a = patterns(&[b], true, None, None);
                let c = patterns(&[w], false, None, None);
                [a, c, a, c, a]
            }
            Shape::MI => {
                let a = patterns(&[fb], true, None, Some(fd));
                let c = patterns(&[fw], false, None, Some(fd));
                if self.test { [a, c, a, c, a] } else { [a, c, patterns(&[0x83], false, None, Some(self.digit)), a, c] }
            }
        };
        let mut i = 0;
        while i < 20 {
            out[i] = groups[i / 4][i % 4];
            i += 1;
        }
        out
    }

    fn width(&self, f: &Fields) -> Size {
        if self.has_rd() { f.rd.size } else { f.size }
    }

    /// 立即数的规范编码：`acc` 为目的是 al / eax（mi 形式为 `false`）
    fn canonical_imm(&self, size: Size, acc: bool, imm: i64) -> u8 {
        if self.test || size == Size::B {
            if acc { ACC } else { FULL }
        } else if i8::try_from(imm).is_ok() {
            IMM8
        } else if acc {
            ACC
        } else {
            FULL
        }
    }

    pub(super) fn state<'a>(&self, f: &Fields) -> OperationState<'a> {
        let mut s = OperationState::default();
        let mut attrs = Vec::new();
        match self.shape {
            Shape::RR => s = s.operand(f.dst).operand(f.src),
            Shape::RI => s = s.operand(f.dst),
            Shape::RM => s = s.operand(f.dst).operands(f.mem.groups()[0]).operands(f.mem.groups()[1]),
            Shape::MR => s = s.operand(f.src).operands(f.mem.groups()[0]).operands(f.mem.groups()[1]),
            Shape::MI => s = s.operands(f.mem.groups()[0]).operands(f.mem.groups()[1]),
        }
        if self.carry {
            s = s.operand(f.flags);
        }
        if matches!(self.shape, Shape::RM | Shape::MR | Shape::MI) {
            attrs.extend(f.mem.attrs());
        }
        if !self.has_rd() {
            attrs.push(int("size", self.width(f).bits().into()));
        }
        if self.has_imm() {
            attrs.push(int("imm", f.imm));
        }
        if f.enc != 0 {
            attrs.push(int("enc", f.enc.into()));
        }
        if self.has_rd() {
            s = s.result(f.rd.into());
        }
        OperationState { attrs, ..s.result(Eflags.into()) }
    }

    /// 每个 operand 分组的大小（mem 的两组可为 0 / 1）
    fn group_count(&self) -> usize {
        let n = match self.shape {
            Shape::RR => 2,
            Shape::RI => 1,
            Shape::RM | Shape::MR => 3,
            Shape::MI => 2,
        };
        n + usize::from(self.carry)
    }

    pub(super) fn try_from(&self, op: &Operation<'_>) -> Result<Fields, ()> {
        if &**op.name() != self.op || op.group_sizes(mlircontext::Part::Operands).len() != self.group_count() {
            return Err(());
        }
        let one = |g: usize| match op.operand_group(g) {
            [v] => Ok(*v),
            _ => Err(()),
        };
        let mut f = Fields::default();
        let next = match self.shape {
            Shape::RR => {
                (f.dst, f.src) = (one(0)?, one(1)?);
                2
            }
            Shape::RI => {
                f.dst = one(0)?;
                1
            }
            Shape::RM | Shape::MR => {
                let v = one(0)?;
                if self.shape == Shape::RM {
                    f.dst = v;
                } else {
                    f.src = v;
                }
                f.mem = Mem::from_op(op, 1)?;
                3
            }
            Shape::MI => {
                f.mem = Mem::from_op(op, 0)?;
                2
            }
        };
        if self.carry {
            f.flags = one(next)?;
        }
        if self.has_rd() {
            f.rd = gpr_result(op.result_types(), true)?;
        } else {
            flags_result(op.result_types())?;
            f.size = Size::from_bits(int_attr(op, "size")?).ok_or(())?;
        }
        if self.has_imm() {
            f.imm = int_attr(op, "imm")?;
            if f.imm != self.width(&f).signed(f.imm) || i32::try_from(f.imm).is_err() && self.width(&f) == Size::Q {
                return Err(());
            }
        }
        f.enc = u8::try_from(opt_int_attr(op, "enc")?).map_err(|_| ())?;
        Ok(f)
    }

    fn ir_slots(&self) -> Vec<Slot> {
        let mut v = match self.shape {
            Shape::RR => alloc::vec![Slot::Value, Slot::Value],
            Shape::RI => alloc::vec![Slot::Value],
            Shape::RM => alloc::vec![Slot::Value, Slot::Mem],
            Shape::MR => alloc::vec![Slot::Mem, Slot::Value],
            Shape::MI => alloc::vec![Slot::Mem],
        };
        if self.carry {
            v.push(Slot::Value);
        }
        v
    }

    pub(super) fn ir_parse<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Fields, ParseError> {
        let IrParts { values, mem, attrs, results } = ir_parse(ssa, p, &self.ir_slots(), &["size", "imm", "enc"])?;
        let mut f = Fields { mem: mem.unwrap_or_default(), ..Fields::default() };
        let mut vs = values.into_iter().flatten();
        match self.shape {
            Shape::RR => (f.dst, f.src) = (vs.next().unwrap_or_default(), vs.next().unwrap_or_default()),
            Shape::RI | Shape::RM => f.dst = vs.next().unwrap_or_default(),
            Shape::MR => f.src = vs.next().unwrap_or_default(),
            Shape::MI => {}
        }
        if self.carry {
            f.flags = vs.next().unwrap_or_default();
        }
        if self.has_rd() {
            let Ok(rd) = gpr_result(&results, true) else { return p.err("结果应为通用寄存器与 !x86.eflags") };
            f.rd = rd;
        } else {
            if flags_result(&results).is_err() {
                return p.err("结果应为 !x86.eflags");
            }
            let Some(size) = attrs[0].and_then(Size::from_bits) else { return p.err("应为属性 `size`（8 / 16 / 32 / 64）") };
            f.size = size;
        }
        if self.has_imm() {
            let Some(imm) = attrs[1] else { return p.err("应为属性 `imm`") };
            let w = self.width(&f);
            if imm != w.signed(imm) || (w == Size::Q && i32::try_from(imm).is_err()) {
                return p.err("立即数超出位宽");
            }
            f.imm = imm;
        }
        f.enc = attrs[2].and_then(|e| u8::try_from(e).ok()).unwrap_or(0);
        Ok(f)
    }

    pub(super) fn ir_print(&self, f: &Fields, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        let mut items = match self.shape {
            Shape::RR => alloc::vec![Item::Value(f.dst), Item::Value(f.src)],
            Shape::RI => alloc::vec![Item::Value(f.dst)],
            Shape::RM => alloc::vec![Item::Value(f.dst), Item::Mem(&f.mem)],
            Shape::MR => alloc::vec![Item::Mem(&f.mem), Item::Value(f.src)],
            Shape::MI => alloc::vec![Item::Mem(&f.mem)],
        };
        if self.carry {
            items.push(Item::Value(f.flags));
        }
        let mut attrs = Vec::new();
        if !self.has_rd() {
            attrs.push(("size", i64::from(f.size.bits())));
        }
        if self.has_imm() {
            attrs.push(("imm", f.imm));
        }
        if f.enc != 0 {
            attrs.push(("enc", i64::from(f.enc)));
        }
        let mut results: Vec<Type<'_>> = Vec::new();
        if self.has_rd() {
            results.push(f.rd.into());
        }
        results.push(Eflags.into());
        ir_print(ssa, p, &items, &attrs, &results)
    }

    pub(super) fn asm_parse<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Fields, ParseError> {
        if p.word()? != self.mnemonic {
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
                        f.mem = Mem::asm_parse(ssa, p)?;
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
                f.mem = Mem::asm_parse(ssa, p)?;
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
        if self.has_rd() {
            p.def_reg(Some(f.rd.unit()));
        }
        p.def_reg(Some(EFLAGS_UNIT));
        Ok(f)
    }

    /// 汇编里立即数的写法
    fn imm_text(&self, size: Size, imm: i64, enc: u8) -> String {
        if size == Size::B || size == Size::Q || enc == IMM8 { format!("{}", size.signed(imm)) } else { format!("{}", size.unsigned(imm)) }
    }

    pub(super) fn asm_print(&self, f: &Fields, ssa: &SsaCfg<'_>) -> Result<String, PrintError> {
        let ph = self.phys(f, ssa)?;
        let size = ph.size;
        let reg = |n: u8| name(Gpr::new(size, n), self.op);
        let mem = || f.mem.asm_print(ssa, self.op);
        let ops = match self.shape {
            Shape::RR => {
                let Rm::Reg(s) = ph.rm else { unreachable!() };
                format!("{}, {}", reg(ph.reg)?, reg(s)?)
            }
            Shape::RI => format!("{}, {}", reg(ph.reg)?, self.imm_text(size, ph.imm, ph.enc)),
            Shape::RM => format!("{}, {} {}", reg(ph.reg)?, size.ptr(), mem()?),
            Shape::MR => format!("{} {}, {}", size.ptr(), mem()?, reg(ph.reg)?),
            Shape::MI => format!("{} {}, {}", size.ptr(), mem()?, self.imm_text(size, ph.imm, ph.enc)),
        };
        Ok(format!("{} {ops}", self.mnemonic))
    }

    /// 字段换成物理编号；立即数编码定下来
    fn phys(&self, f: &Fields, ssa: &SsaCfg<'_>) -> Result<Phys, PrintError> {
        let size = self.width(f);
        if self.carry {
            check_flags(ssa, f.flags, self.op)?;
        }
        let rd = |v: ValueId| gpr_read(ssa, v, size, self.op).and_then(|g| phys(g, self.op));
        let (reg, rm) = match self.shape {
            Shape::RR => (rd(f.dst)?, Rm::Reg(rd(f.src)?)),
            Shape::RI => (rd(f.dst)?, Rm::Reg(0)),
            Shape::RM => (rd(f.dst)?, Rm::Mem(f.mem.phys(ssa, self.op)?)),
            Shape::MR => (rd(f.src)?, Rm::Mem(f.mem.phys(ssa, self.op)?)),
            Shape::MI => (0, Rm::Mem(f.mem.phys(ssa, self.op)?)),
        };
        if self.has_rd() && f.rd.num != Some(reg) {
            return Err(PrintError::new(format!("{}: 结果须写回第一个操作数的寄存器", self.op)));
        }
        let enc = if self.has_imm() && f.enc == 0 { self.canonical_imm(size, self.shape == Shape::RI && reg == 0, f.imm) } else { f.enc };
        Ok(Phys { size, reg, rm, imm: f.imm, enc })
    }

    fn emit(&self, ph: &Phys, out: &mut McOut) -> Result<(), PrintError> {
        let byte = ph.size == Size::B;
        let pick = |(b, w): (u8, u8)| if byte { b } else { w };
        let rex8 = |n: u8| byte && (4..8).contains(&n);
        let opcode: [u8; 1];
        let mut e: Enc<'_> = sized(ph.size);
        match self.shape {
            Shape::RR => {
                let Rm::Reg(s) = ph.rm else { unreachable!() };
                e.rex = rex8(ph.reg) || rex8(s);
                if ph.enc == 1 && !self.test {
                    opcode = [pick(self.op_rm())];
                    e.opcode = &opcode;
                    let rm = Rm::Reg(s);
                    return Enc { modrm: Some((ph.reg, &rm)), ..e }.emit(out, self.op);
                }
                opcode = [pick(self.op_mr())];
                e.opcode = &opcode;
                let rm = Rm::Reg(ph.reg);
                Enc { modrm: Some((s, &rm)), ..e }.emit(out, self.op)
            }
            Shape::RM | Shape::MR => {
                e.rex = rex8(ph.reg);
                opcode = [pick(if self.shape == Shape::RM { self.op_rm() } else { self.op_mr() })];
                e.opcode = &opcode;
                Enc { modrm: Some((ph.reg, &ph.rm)), ..e }.emit(out, self.op)
            }
            Shape::RI | Shape::MI => {
                let rm = if self.shape == Shape::RI { Rm::Reg(ph.reg) } else { ph.rm.clone() };
                if self.shape == Shape::RI {
                    e.rex = rex8(ph.reg);
                }
                let (fb, fw, fd) = self.op_full();
                match ph.enc {
                    ACC if self.shape == Shape::RI && ph.reg == 0 => {
                        opcode = [pick(self.op_acc())];
                        e.opcode = &opcode;
                        Enc { imm: Imm::full(ph.size, ph.imm), ..e }.emit(out, self.op)
                    }
                    IMM8 if !byte && !self.test && i8::try_from(ph.imm).is_ok() => {
                        opcode = [0x83];
                        e.opcode = &opcode;
                        Enc { modrm: Some((self.digit, &rm)), imm: Imm::B(ph.imm), ..e }.emit(out, self.op)
                    }
                    FULL => {
                        opcode = [if byte { fb } else { fw }];
                        e.opcode = &opcode;
                        Enc { modrm: Some((fd, &rm)), imm: Imm::full(ph.size, ph.imm), ..e }.emit(out, self.op)
                    }
                    _ => Err(PrintError::new(format!("{}: 编码变体 enc = {} 不适用", self.op, ph.enc))),
                }
            }
        }
    }

    /// 读一条指令：返回编码层面的内容与字节数（不合本形式返回 `None`）
    fn decode(&self, b: &[u8]) -> Option<(Phys, usize)> {
        let pre = prefix(b);
        let opc = *b.get(pre.len)?;
        let rest = &b[pre.len + 1..];
        let (mb, mw) = self.op_mr();
        let (rb, rw) = self.op_rm();
        let (ab, aw) = self.op_acc();
        let (fb, fw, fd) = self.op_full();
        let byte_of = |(b8, w): (u8, u8)| if opc == b8 { Some(true) } else if opc == w { Some(false) } else { None };
        let (ph, n) = match self.shape {
            Shape::RR => {
                let (byte, rev) = match (byte_of((mb, mw)), byte_of((rb, rw))) {
                    (Some(byte), _) => (byte, false),
                    (None, Some(byte)) if !self.test => (byte, true),
                    _ => return None,
                };
                let (reg, rm, n) = modrm(rest, pre.rex)?;
                let Rm::Reg(r) = rm else { return None };
                let (dst, src) = if rev { (reg, r) } else { (r, reg) };
                (Phys { size: pre.size(byte), reg: dst, rm: Rm::Reg(src), imm: 0, enc: u8::from(rev) }, n)
            }
            Shape::RM | Shape::MR => {
                let byte = byte_of(if self.shape == Shape::RM { (rb, rw) } else { (mb, mw) })?;
                let (reg, rm, n) = modrm(rest, pre.rex)?;
                if !matches!(rm, Rm::Mem(_)) {
                    return None;
                }
                (Phys { size: pre.size(byte), reg, rm, imm: 0, enc: 0 }, n)
            }
            Shape::RI | Shape::MI => {
                let (byte, enc, n, rm) = if let (Shape::RI, Some(byte)) = (self.shape, byte_of((ab, aw))) {
                    (byte, ACC, 0, Rm::Reg(0))
                } else {
                    let (byte, enc) = if opc == 0x83 && !self.test {
                        (false, IMM8)
                    } else {
                        (byte_of((fb, fw))?, FULL)
                    };
                    let (digit, rm, n) = modrm(rest, pre.rex)?;
                    if digit & 7 != if enc == IMM8 { self.digit } else { fd } || pre.rex & 4 != 0 {
                        return None;
                    }
                    if matches!(rm, Rm::Reg(_)) != (self.shape == Shape::RI) {
                        return None;
                    }
                    (byte, enc, n, rm)
                };
                let size = pre.size(byte);
                let len = if enc == IMM8 { 1 } else { Imm::full(size, 0).len() };
                let imm = size.signed(read_imm(&rest[n..], len)?);
                let reg = match &rm {
                    Rm::Reg(r) if self.shape == Shape::RI => *r,
                    _ => 0,
                };
                (Phys { size, reg, rm, imm, enc }, n + len)
            }
        };
        Some((ph, pre.len + 1 + n))
    }

    pub(super) fn mc_parse<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Fields, ParseError> {
        let b = p.peek_bytes();
        let Some((ph, n)) = self.decode(b) else { return p.err(format!("不是 {} 的编码", self.op)) };
        // 重新编码须逐字节一致（多余的前缀、ah 一类寄存器都在这里挡下）
        let mut again = McOut::new();
        if self.emit(&ph, &mut again).is_err() || again.as_bytes() != &b[..n] {
            return p.err(format!("{}：编码不是本方言能逐字节读回的形式", self.op));
        }
        p.advance(n);
        // 规范编码不记 enc
        let enc = if self.has_imm() && ph.enc == self.canonical_imm(ph.size, self.shape == Shape::RI && ph.reg == 0, ph.imm) { 0 } else { ph.enc };
        let mut f = Fields { imm: ph.imm, enc, ..Fields::default() };
        let read = |ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>, n: u8| {
            let g = Gpr::new(ph.size, n);
            p.read_reg(ssa, g.unit(), g.into())
        };
        match (self.shape, &ph.rm) {
            (Shape::RR, Rm::Reg(s)) => {
                f.dst = read(ssa, p, ph.reg);
                f.src = read(ssa, p, *s);
            }
            (Shape::RI, _) => f.dst = read(ssa, p, ph.reg),
            (Shape::RM, Rm::Mem(m)) => {
                f.mem = Mem::read(ssa, p, m.clone());
                f.dst = read(ssa, p, ph.reg);
            }
            (Shape::MR, Rm::Mem(m)) => {
                f.mem = Mem::read(ssa, p, m.clone());
                f.src = read(ssa, p, ph.reg);
            }
            (Shape::MI, Rm::Mem(m)) => f.mem = Mem::read(ssa, p, m.clone()),
            _ => return p.err("内部错误：形式与 r/m 不符"),
        }
        if self.carry {
            f.flags = p.read_reg(ssa, EFLAGS_UNIT, Eflags.into());
        }
        if self.has_rd() {
            f.rd = Gpr::new(ph.size, ph.reg);
            p.def_reg(Some(f.rd.unit()));
        } else {
            f.size = ph.size;
        }
        p.def_reg(Some(EFLAGS_UNIT));
        Ok(f)
    }

    pub(super) fn mc_print(&self, f: &Fields, ssa: &SsaCfg<'_>, out: &mut McOut) -> Result<(), PrintError> {
        let ph = self.phys(f, ssa)?;
        self.emit(&ph, out)
    }
}
