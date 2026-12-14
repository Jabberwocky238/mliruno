//! `.eh_frame`（DWARF 调用帧信息，展开用；格式见 LSB 的 "Exception Frames"）：一个 CIE（目标的约定，[`CallFrame`]）
//! 加每个有调用帧信息的函数一个 FDE。函数里的调用帧信息是寄存器分配放在序言之后的伪 op（如 `aarch64.cfi`），
//! 编码时按各 op 的偏移换成 FDE 里的行（[`Row`]）。
//!
//! - CIE：版本 1，增强串 `zR`，FDE 里的地址按 `DW_EH_PE_pcrel | DW_EH_PE_sdata4` 编码；初始规则是进入函数时的 CFA
//!   （与返回地址的存放处）。
//! - FDE：`pc_begin` 是指向函数符号的 PC 相对 32 位重定位（fixup `prel32`），`pc_range` 是函数的字节数。
//! - 链接器负责结尾的零长度项与 `.eh_frame_hdr`。

use alloc::vec::Vec;

use crate::object::{Layout, Object, Reloc, RelocTarget, SectionKind, SymbolId};
use crate::CallFrame;

/// 调用帧信息的一行（与 `aarch64.cfi` 等伪 op 的字段相同）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Row {
    /// 在函数里的字节偏移：从这里起生效
    pub(crate) pc: u64,
    pub(crate) rule: Rule,
}

/// 调用帧规则
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Rule {
    /// CFA = 当前 CFA 寄存器 + 偏移
    CfaOffset(i64),
    /// CFA = 寄存器 + 偏移
    Cfa(u16, i64),
    /// 寄存器存在 CFA + 偏移处
    Offset(u16, i64),
}

/// 一个函数的 FDE 的来源
pub(crate) struct Frame {
    pub(crate) symbol: SymbolId,
    pub(crate) size: u64,
    pub(crate) rows: Vec<Row>,
}

const DW_CFA_ADVANCE_LOC: u8 = 0x40;
const DW_CFA_OFFSET: u8 = 0x80;
const DW_CFA_ADVANCE_LOC1: u8 = 0x02;
const DW_CFA_ADVANCE_LOC2: u8 = 0x03;
const DW_CFA_ADVANCE_LOC4: u8 = 0x04;
const DW_CFA_DEF_CFA: u8 = 0x0c;
const DW_CFA_DEF_CFA_OFFSET: u8 = 0x0e;
const DW_CFA_OFFSET_EXTENDED_SF: u8 = 0x11;
const DW_EH_PE_PCREL_SDATA4: u8 = 0x1b;

/// 字节流（按目标字节序写定长字段）
struct Out {
    bytes: Vec<u8>,
    big_endian: bool,
}

impl Out {
    fn u8(&mut self, v: u8) {
        self.bytes.push(v);
    }

    fn u32(&mut self, v: u32) {
        let b = if self.big_endian { v.to_be_bytes() } else { v.to_le_bytes() };
        self.bytes.extend_from_slice(&b);
    }

    fn uleb(&mut self, mut v: u64) {
        loop {
            let b = (v & 0x7f) as u8;
            v >>= 7;
            if v == 0 {
                self.bytes.push(b);
                return;
            }
            self.bytes.push(b | 0x80);
        }
    }

    fn sleb(&mut self, mut v: i64) {
        loop {
            let b = (v & 0x7f) as u8;
            v >>= 7;
            let done = (v == 0 && b & 0x40 == 0) || (v == -1 && b & 0x40 != 0);
            self.bytes.push(if done { b } else { b | 0x80 });
            if done {
                return;
            }
        }
    }

    /// 改写 `at` 处的 32 位字段
    fn patch_u32(&mut self, at: usize, v: u32) {
        let b = if self.big_endian { v.to_be_bytes() } else { v.to_le_bytes() };
        self.bytes[at..at + 4].copy_from_slice(&b);
    }

    /// 从 `start`（长度字段）起的一项补齐到 `align` 字节（`DW_CFA_nop` 为 0），再回填长度（不含长度字段本身）
    fn close(&mut self, start: usize, align: usize) {
        while (self.bytes.len() - start) % align != 0 {
            self.bytes.push(0);
        }
        let len = (self.bytes.len() - start - 4) as u32;
        self.patch_u32(start, len);
    }

    /// 寄存器 `reg` 存在 CFA + `offset` 处
    fn offset(&mut self, cf: &CallFrame, reg: u16, offset: i64) {
        let k = offset / i64::from(cf.data_align);
        if reg < 64 && k >= 0 {
            self.u8(DW_CFA_OFFSET | reg as u8);
            self.uleb(k as u64);
        } else {
            self.u8(DW_CFA_OFFSET_EXTENDED_SF);
            self.uleb(u64::from(reg));
            self.sleb(k);
        }
    }

    /// 往前走 `delta` 字节（按代码对齐因子缩放）
    fn advance(&mut self, cf: &CallFrame, delta: u64) {
        let k = delta / u64::from(cf.code_align.max(1));
        match k {
            0 => {}
            1..0x40 => self.u8(DW_CFA_ADVANCE_LOC | k as u8),
            0x40..0x100 => {
                self.u8(DW_CFA_ADVANCE_LOC1);
                self.u8(k as u8);
            }
            0x100..0x1_0000 => {
                self.u8(DW_CFA_ADVANCE_LOC2);
                let b = if self.big_endian { (k as u16).to_be_bytes() } else { (k as u16).to_le_bytes() };
                self.bytes.extend_from_slice(&b);
            }
            _ => {
                self.u8(DW_CFA_ADVANCE_LOC4);
                self.u32(k as u32);
            }
        }
    }
}

/// 把 `frames` 写成 `.eh_frame` 节（没有函数时不建节）
pub(crate) fn eh_frame(obj: &mut Object, layout: &Layout, cf: &CallFrame, frames: &[Frame]) {
    if frames.is_empty() {
        return;
    }
    let align = usize::from(layout.ptr_bytes);
    let mut o = Out { bytes: Vec::new(), big_endian: layout.big_endian };
    // CIE
    o.u32(0);
    o.u32(0);
    o.u8(1);
    o.bytes.extend_from_slice(b"zR\0");
    o.uleb(u64::from(cf.code_align));
    o.sleb(i64::from(cf.data_align));
    o.u8(cf.ra_column);
    o.uleb(1);
    o.u8(DW_EH_PE_PCREL_SDATA4);
    o.u8(DW_CFA_DEF_CFA);
    o.uleb(u64::from(cf.cfa_reg));
    o.uleb(u64::from(cf.cfa_offset));
    if let Some(at) = cf.ra_saved {
        o.offset(cf, u16::from(cf.ra_column), i64::from(at));
    }
    o.close(0, align);
    // 各 FDE：（`pc_begin` 字段的偏移，函数符号）
    let mut fields = Vec::with_capacity(frames.len());
    for f in frames {
        let start = o.bytes.len();
        o.u32(0);
        // CIE 指针：从这个字段到 CIE 开头的距离
        o.u32((start + 4) as u32);
        fields.push((o.bytes.len() as u64, f.symbol));
        o.u32(0);
        o.u32(f.size as u32);
        o.uleb(0);
        let mut pc = 0;
        for r in &f.rows {
            o.advance(cf, r.pc - pc);
            pc = r.pc;
            match r.rule {
                Rule::CfaOffset(k) => {
                    o.u8(DW_CFA_DEF_CFA_OFFSET);
                    o.uleb(k as u64);
                }
                Rule::Cfa(reg, k) => {
                    o.u8(DW_CFA_DEF_CFA);
                    o.uleb(u64::from(reg));
                    o.uleb(k as u64);
                }
                Rule::Offset(reg, k) => o.offset(cf, reg, k),
            }
        }
        o.close(start, align);
    }
    let s = obj.add_section(".eh_frame", SectionKind::ReadOnly, layout.ptr_bytes.into());
    let base = obj.append(s, &o.bytes, layout.ptr_bytes.into(), 0);
    for (at, symbol) in fields {
        obj.add_reloc(s, Reloc { insn: base + at, len: 4, at: 0, fixup: "prel32", target: RelocTarget::Symbol(symbol), addend: 0 });
    }
}
