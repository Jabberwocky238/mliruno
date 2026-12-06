//! 传送一族的共用实现：`mov` 的五种操作数形式（各是一个 op）与 `lea`。不是 op。
//!
//! ```text
//! rr   mov r/m, r    88 / 89 /r            另一方向 8A / 8B /r（属性 enc = 1）
//! ri   mov r, imm    B0+r ib、B8+r iw/id、REX.W C7 /0 id（64 位、32 位有符号内）、REX.W B8+r io（movabs）；C6 / C7 /0（enc = 2）
//! rm   mov r, [m]    8A / 8B /r
//! mr   mov [m], r    88 / 89 /r
//! mi   mov [m], imm  C6 /0 ib、C7 /0 iz
//! lea  lea r, [m]    8D /r（32 / 64 位）
//! ```
//!
//! - 位宽取自结果寄存器的类型；mr / mi 没有结果，用属性 `size`。不改条件标志。
//! - 写 8 / 16 位只改低位：rr / ri / rm 另读目的寄存器的旧值（最后一个 operand，可选），结果即新旧合并（SPEC 6.9 x86 预定）。
//! - ri 的编码按值取最短（同 llvm-mc）：64 位放得进 32 位有符号数时 `C7 /0`，否则 `movabs`（汇编打印 `movabs`）；
//!   别的编码用属性 `enc` 记下（2：C6 / C7 /0，3：B0 / B8+r）。
//! - IR 文字：rr ` %src, %old : .. -> !x86.r8<0>`；ri ` [imm = 1] : -> !x86.r32<0>`；rm ` [%b + 8] : ..`；
//!   mr ` [%b], %src [size = 64] : ..`；mi ` [%b] [size = 32, imm = 5] : ..`；lea ` [%b + %i * 2 - 4] : .. -> !x86.r64<0>`

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Operation, OperationState, Type, ValueId};

use super::common::{IrParts, Item, Slot, asm_gpr, asm_imm, asm_ptr, at_gpr, gpr_read, gpr_result, int, int_attr, ir_parse, ir_print, name, opt_int_attr, phys};
use super::enc::{Enc, Imm, Rm, imm as read_imm, modrm, patterns, prefix, sized};
use super::mem::Mem;
use super::reg::{Gpr, Size};
use crate::{AsmCursor, Cursor, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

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
    /// 编码变体（见模块文档）
    pub(super) enc: u8,
}

/// `enc`：C6 / C7 /0
const FULL: u8 = 2;
/// `enc`：B0 / B8+r
const SHORT: u8 = 3;

/// 编码层面的一条指令
#[derive(Debug, Clone, PartialEq, Eq)]
struct Phys {
    size: Size,
    /// 目的（rr / ri / rm / lea）或源（mr）
    reg: u8,
    /// rr：源；其余：内存（ri 不用）
    rm: Rm,
    imm: i64,
    enc: u8,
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

    pub(super) const fn patterns(&self) -> [(u64, u64); 16] {
        let g: [[(u64, u64); 4]; 4] = match self.shape {
            Shape::RR => [
                patterns(&[0x88], true, Some(true), None),
                patterns(&[0x89], false, Some(true), None),
                patterns(&[0x8A], true, Some(true), None),
                patterns(&[0x8B], false, Some(true), None),
            ],
            Shape::RI => [
                patterns(&[0xB0], true, None, None),
                patterns(&[0xC7], false, Some(true), Some(0)),
                patterns(&[0xC6], true, Some(true), Some(0)),
                patterns(&[0xC6], true, Some(true), Some(0)),
            ],
            Shape::RM => [patterns(&[0x8A], true, None, None), patterns(&[0x8B], false, None, None), patterns(&[0x8A], true, None, None), patterns(&[0x8B], false, None, None)],
            Shape::MR => [patterns(&[0x88], true, None, None), patterns(&[0x89], false, None, None), patterns(&[0x88], true, None, None), patterns(&[0x89], false, None, None)],
            Shape::MI => [patterns(&[0xC6], true, None, Some(0)), patterns(&[0xC7], false, None, Some(0)), patterns(&[0xC6], true, None, Some(0)), patterns(&[0xC7], false, None, Some(0))],
            Shape::Lea => [patterns(&[0x8D], false, None, None); 4],
        };
        let mut out = [(0u64, 0u64); 16];
        let mut i = 0;
        while i < 16 {
            out[i] = g[i / 4][i % 4];
            // ri 的 B0+r / B8+r：opcode 的低 3 位是寄存器
            if matches!(self.shape, Shape::RI) && i < 4 {
                let (m, v) = out[i];
                let at = if v & 0xF0 == 0x40 { 8 } else { 0 };
                // 只认 opcode 的高 4 位（B0..BF 包含 8 位与 16 / 32 / 64 位两组）
                out[i] = (m & !(0x0F << at), v & !(0x0F << at));
            }
            i += 1;
        }
        out
    }

    fn width(&self, f: &Fields) -> Size {
        if self.has_rd() { f.rd.size } else { f.size }
    }

    /// ri 的规范编码
    fn canonical(size: Size, imm: i64) -> u8 {
        if size == Size::Q && i32::try_from(imm).is_ok() { FULL } else { SHORT }
    }

    pub(super) fn state<'a>(&self, f: &Fields) -> OperationState<'a> {
        let mut s = OperationState::default();
        let [b, i] = f.mem.groups();
        s = match self.shape {
            Shape::RR => s.operand(f.src).operands(f.old),
            Shape::RI => s.operands(f.old),
            Shape::RM => s.operands(b).operands(i).operands(f.old),
            Shape::MR => s.operand(f.src).operands(b).operands(i),
            Shape::MI | Shape::Lea => s.operands(b).operands(i),
        };
        let mut attrs = Vec::new();
        if !matches!(self.shape, Shape::RR | Shape::RI) {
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
        OperationState { attrs, ..s }
    }

    fn group_count(&self) -> usize {
        match self.shape {
            Shape::RR => 2,
            Shape::RI => 1,
            Shape::RM | Shape::MR => 3,
            Shape::MI | Shape::Lea => 2,
        }
    }

    pub(super) fn try_from(&self, op: &Operation<'_>) -> Result<Fields, ()> {
        if &**op.name() != self.op || op.group_sizes(mlircontext::Part::Operands).len() != self.group_count() {
            return Err(());
        }
        let one = |g: usize| match op.operand_group(g) {
            [v] => Ok(*v),
            _ => Err(()),
        };
        let opt = |g: usize| match op.operand_group(g) {
            [] => Ok(None),
            [v] => Ok(Some(*v)),
            _ => Err(()),
        };
        let mut f = Fields::default();
        match self.shape {
            Shape::RR => (f.src, f.old) = (one(0)?, opt(1)?),
            Shape::RI => f.old = opt(0)?,
            Shape::RM => (f.mem, f.old) = (Mem::from_op(op, 0)?, opt(2)?),
            Shape::MR => (f.src, f.mem) = (one(0)?, Mem::from_op(op, 1)?),
            Shape::MI | Shape::Lea => f.mem = Mem::from_op(op, 0)?,
        }
        if self.has_rd() {
            f.rd = gpr_result(op.result_types(), false)?;
        } else {
            if !op.results().is_empty() {
                return Err(());
            }
            f.size = Size::from_bits(int_attr(op, "size")?).ok_or(())?;
        }
        if self.has_imm() {
            f.imm = int_attr(op, "imm")?;
        }
        f.enc = u8::try_from(opt_int_attr(op, "enc")?).map_err(|_| ())?;
        self.check(&f).map_err(|_| ())?;
        Ok(f)
    }

    /// 字段之间是否自洽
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

    fn ir_slots(&self) -> Vec<Slot> {
        match self.shape {
            Shape::RR => alloc::vec![Slot::Value, Slot::OptValue],
            Shape::RI => alloc::vec![Slot::OptValue],
            Shape::RM => alloc::vec![Slot::Mem, Slot::OptValue],
            Shape::MR => alloc::vec![Slot::Mem, Slot::Value],
            Shape::MI | Shape::Lea => alloc::vec![Slot::Mem],
        }
    }

    pub(super) fn ir_parse<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Fields, ParseError> {
        let IrParts { values, mem, attrs, results } = ir_parse(ssa, p, &self.ir_slots(), &["size", "imm", "enc"])?;
        let mut f = Fields { mem: mem.unwrap_or_default(), ..Fields::default() };
        match self.shape {
            Shape::RR => (f.src, f.old) = (values[0].unwrap_or_default(), values[1]),
            Shape::RI | Shape::RM => f.old = values[0],
            Shape::MR => f.src = values[0].unwrap_or_default(),
            Shape::MI | Shape::Lea => {}
        }
        if self.has_rd() {
            let Ok(rd) = gpr_result(&results, false) else { return p.err("结果应为一个通用寄存器") };
            f.rd = rd;
        } else {
            if !results.is_empty() {
                return p.err("没有结果");
            }
            let Some(size) = attrs[0].and_then(Size::from_bits) else { return p.err("应为属性 `size`（8 / 16 / 32 / 64）") };
            f.size = size;
        }
        if self.has_imm() {
            let Some(imm) = attrs[1] else { return p.err("应为属性 `imm`") };
            f.imm = imm;
        }
        f.enc = attrs[2].and_then(|e| u8::try_from(e).ok()).unwrap_or(0);
        if let Err(e) = self.check(&f) {
            return p.err(e);
        }
        Ok(f)
    }

    pub(super) fn ir_print(&self, f: &Fields, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        let mut items = match self.shape {
            Shape::RR => alloc::vec![Item::Value(f.src)],
            Shape::RI => alloc::vec![],
            Shape::RM | Shape::MI | Shape::Lea => alloc::vec![Item::Mem(&f.mem)],
            Shape::MR => alloc::vec![Item::Mem(&f.mem), Item::Value(f.src)],
        };
        items.extend(f.old.map(Item::Value));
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
        let results: Vec<Type<'_>> = if self.has_rd() { alloc::vec![f.rd.into()] } else { Vec::new() };
        ir_print(ssa, p, &items, &attrs, &results)
    }

    pub(super) fn asm_parse<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Fields, ParseError> {
        let m = p.word()?;
        let movabs = m == "movabs";
        if m != self.mnemonic() && !(movabs && self.shape == Shape::RI) {
            return p.err(format!("不是 {}", self.mnemonic()));
        }
        let mut f = Fields::default();
        let mut dst = None;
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
                            if Self::canonical(d.size, f.imm) != SHORT {
                                f.enc = SHORT;
                            }
                        }
                    }
                    Shape::Lea => f.mem = Mem::asm_parse(ssa, p)?,
                    _ => {
                        p.ws();
                        let save = p.pos();
                        if p.eat("[") {
                            p.reset(save);
                        } else if asm_ptr(p)? != d.size {
                            return p.err("内存宽度与寄存器不一致");
                        }
                        f.mem = Mem::asm_parse(ssa, p)?;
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
        if let Some(d) = dst {
            p.def_reg(Some(d.unit()));
        }
        Ok(f)
    }

    pub(super) fn asm_print(&self, f: &Fields, ssa: &SsaCfg<'_>) -> Result<String, PrintError> {
        let ph = self.phys(f, ssa)?;
        let size = ph.size;
        let reg = |n: u8| name(Gpr::new(size, n), self.op);
        let mem = || f.mem.asm_print(ssa, self.op);
        let imm = |v: i64| if size == Size::B || size == Size::Q { format!("{}", size.signed(v)) } else { format!("{}", size.unsigned(v)) };
        Ok(match self.shape {
            Shape::RR => {
                let Rm::Reg(s) = ph.rm else { unreachable!() };
                format!("mov {}, {}", reg(ph.reg)?, reg(s)?)
            }
            Shape::RI if size == Size::Q && ph.enc == SHORT => format!("movabs {}, {}", reg(ph.reg)?, imm(ph.imm)),
            Shape::RI => format!("mov {}, {}", reg(ph.reg)?, imm(ph.imm)),
            Shape::RM => format!("mov {}, {} {}", reg(ph.reg)?, size.ptr(), mem()?),
            Shape::MR => format!("mov {} {}, {}", size.ptr(), mem()?, reg(ph.reg)?),
            Shape::MI => format!("mov {} {}, {}", size.ptr(), mem()?, imm(ph.imm)),
            Shape::Lea => format!("lea {}, {}", reg(ph.reg)?, mem()?),
        })
    }

    fn phys(&self, f: &Fields, ssa: &SsaCfg<'_>) -> Result<Phys, PrintError> {
        self.check(f).map_err(|e| PrintError::new(format!("{}: {e}", self.op)))?;
        let size = self.width(f);
        if let Some(o) = f.old
            && gpr_read(ssa, o, size, self.op)?.num != f.rd.num
        {
            return Err(PrintError::new(format!("{}: 旧值须来自目的寄存器", self.op)));
        }
        let rd = |v: ValueId| gpr_read(ssa, v, size, self.op).and_then(|g| phys(g, self.op));
        let mem = || f.mem.phys(ssa, self.op).map(Rm::Mem);
        let (reg, rm) = match self.shape {
            Shape::RR => (phys(f.rd, self.op)?, Rm::Reg(rd(f.src)?)),
            Shape::RI => (phys(f.rd, self.op)?, Rm::Reg(0)),
            Shape::RM | Shape::Lea => (phys(f.rd, self.op)?, mem()?),
            Shape::MR => (rd(f.src)?, mem()?),
            Shape::MI => (0, mem()?),
        };
        let enc = if self.shape == Shape::RI && f.enc == 0 { Self::canonical(size, f.imm) } else { f.enc };
        Ok(Phys { size, reg, rm, imm: f.imm, enc })
    }

    fn emit(&self, ph: &Phys, out: &mut McOut) -> Result<(), PrintError> {
        let byte = ph.size == Size::B;
        let pick = |b: u8, w: u8| if byte { b } else { w };
        let rex8 = |n: u8| byte && (4..8).contains(&n);
        let opcode: [u8; 1];
        let mut e: Enc<'_> = sized(ph.size);
        match self.shape {
            Shape::RR => {
                let Rm::Reg(s) = ph.rm else { unreachable!() };
                e.rex = rex8(ph.reg) || rex8(s);
                if ph.enc == 1 {
                    opcode = [pick(0x8A, 0x8B)];
                    let rm = Rm::Reg(s);
                    return Enc { opcode: &opcode, modrm: Some((ph.reg, &rm)), ..e }.emit(out, self.op);
                }
                opcode = [pick(0x88, 0x89)];
                let rm = Rm::Reg(ph.reg);
                Enc { opcode: &opcode, modrm: Some((s, &rm)), ..e }.emit(out, self.op)
            }
            Shape::RI => {
                e.rex = rex8(ph.reg);
                match ph.enc {
                    SHORT => {
                        opcode = [pick(0xB0, 0xB8)];
                        let imm = if ph.size == Size::Q { Imm::Q(ph.imm) } else { Imm::full(ph.size, ph.imm) };
                        Enc { opcode: &opcode, plus: Some(ph.reg), imm, ..e }.emit(out, self.op)
                    }
                    FULL if ph.size != Size::Q || i32::try_from(ph.imm).is_ok() => {
                        opcode = [pick(0xC6, 0xC7)];
                        let rm = Rm::Reg(ph.reg);
                        Enc { opcode: &opcode, modrm: Some((0, &rm)), imm: Imm::full(ph.size, ph.imm), ..e }.emit(out, self.op)
                    }
                    _ => Err(PrintError::new(format!("{}: 编码变体 enc = {} 不适用", self.op, ph.enc))),
                }
            }
            Shape::RM | Shape::MR | Shape::Lea => {
                e.rex = rex8(ph.reg);
                opcode = [match self.shape {
                    Shape::RM => pick(0x8A, 0x8B),
                    Shape::MR => pick(0x88, 0x89),
                    _ => 0x8D,
                }];
                Enc { opcode: &opcode, modrm: Some((ph.reg, &ph.rm)), ..e }.emit(out, self.op)
            }
            Shape::MI => {
                opcode = [pick(0xC6, 0xC7)];
                Enc { opcode: &opcode, modrm: Some((0, &ph.rm)), imm: Imm::full(ph.size, ph.imm), ..e }.emit(out, self.op)
            }
        }
    }

    fn decode(&self, b: &[u8]) -> Option<(Phys, usize)> {
        let pre = prefix(b);
        let opc = *b.get(pre.len)?;
        let rest = &b[pre.len + 1..];
        let (ph, n) = match self.shape {
            Shape::RR => {
                let (byte, rev) = match opc {
                    0x88 => (true, false),
                    0x89 => (false, false),
                    0x8A => (true, true),
                    0x8B => (false, true),
                    _ => return None,
                };
                let (reg, rm, n) = modrm(rest, pre.rex)?;
                let Rm::Reg(r) = rm else { return None };
                let (dst, src) = if rev { (reg, r) } else { (r, reg) };
                (Phys { size: pre.size(byte), reg: dst, rm: Rm::Reg(src), imm: 0, enc: u8::from(rev) }, n)
            }
            Shape::RI => {
                if opc & 0xF0 == 0xB0 {
                    let byte = opc < 0xB8;
                    let size = pre.size(byte);
                    let reg = (opc & 7) | (pre.rex & 1) << 3;
                    let len = if size == Size::Q { 8 } else { Imm::full(size, 0).len() };
                    let imm = size.signed(read_imm(rest, len)?);
                    (Phys { size, reg, rm: Rm::Reg(0), imm, enc: SHORT }, len)
                } else {
                    let byte = match opc {
                        0xC6 => true,
                        0xC7 => false,
                        _ => return None,
                    };
                    let (digit, rm, n) = modrm(rest, pre.rex)?;
                    let Rm::Reg(reg) = rm else { return None };
                    if digit != 0 {
                        return None;
                    }
                    let size = pre.size(byte);
                    let len = Imm::full(size, 0).len();
                    let imm = size.signed(read_imm(&rest[n..], len)?);
                    (Phys { size, reg, rm: Rm::Reg(0), imm, enc: FULL }, n + len)
                }
            }
            Shape::RM | Shape::MR | Shape::Lea => {
                let byte = match (self.shape, opc) {
                    (Shape::RM, 0x8A) | (Shape::MR, 0x88) => true,
                    (Shape::RM, 0x8B) | (Shape::MR, 0x89) | (Shape::Lea, 0x8D) => false,
                    _ => return None,
                };
                let (reg, rm, n) = modrm(rest, pre.rex)?;
                if !matches!(rm, Rm::Mem(_)) {
                    return None;
                }
                (Phys { size: pre.size(byte), reg, rm, imm: 0, enc: 0 }, n)
            }
            Shape::MI => {
                let byte = match opc {
                    0xC6 => true,
                    0xC7 => false,
                    _ => return None,
                };
                let (digit, rm, n) = modrm(rest, pre.rex)?;
                if digit != 0 || !matches!(rm, Rm::Mem(_)) {
                    return None;
                }
                let size = pre.size(byte);
                let len = Imm::full(size, 0).len();
                let imm = size.signed(read_imm(&rest[n..], len)?);
                (Phys { size, reg: 0, rm, imm, enc: 0 }, n + len)
            }
        };
        Some((ph, pre.len + 1 + n))
    }

    pub(super) fn mc_parse<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Fields, ParseError> {
        let b = p.peek_bytes();
        let Some((ph, n)) = self.decode(b) else { return p.err(format!("不是 {} 的编码", self.op)) };
        let mut again = McOut::new();
        if self.emit(&ph, &mut again).is_err() || again.as_bytes() != &b[..n] {
            return p.err(format!("{}：编码不是本方言能逐字节读回的形式", self.op));
        }
        if self.shape == Shape::Lea && ph.size < Size::D {
            return p.err("16 位 lea 暂不支持");
        }
        p.advance(n);
        // 规范编码不记 enc
        let enc = if self.shape == Shape::RI && ph.enc == Self::canonical(ph.size, ph.imm) { 0 } else { ph.enc };
        let mut f = Fields { imm: ph.imm, enc, ..Fields::default() };
        let read = |ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>, n: u8| {
            let g = Gpr::new(ph.size, n);
            p.read_reg(ssa, g.unit(), g.into())
        };
        match (self.shape, &ph.rm) {
            (Shape::RR, Rm::Reg(s)) => f.src = read(ssa, p, *s),
            (Shape::RI, _) => {}
            (Shape::MR, Rm::Mem(m)) => {
                f.mem = Mem::read(ssa, p, m.clone());
                f.src = read(ssa, p, ph.reg);
            }
            (_, Rm::Mem(m)) => f.mem = Mem::read(ssa, p, m.clone()),
            _ => return p.err("内部错误：形式与 r/m 不符"),
        }
        if self.has_rd() {
            f.rd = Gpr::new(ph.size, ph.reg);
            if self.merges() && ph.size.partial() {
                f.old = Some(read(ssa, p, ph.reg));
            }
            p.def_reg(Some(f.rd.unit()));
        } else {
            f.size = ph.size;
        }
        Ok(f)
    }

    pub(super) fn mc_print(&self, f: &Fields, ssa: &SsaCfg<'_>, out: &mut McOut) -> Result<(), PrintError> {
        let ph = self.phys(f, ssa)?;
        self.emit(&ph, out)
    }
}
