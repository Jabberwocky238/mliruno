//! AArch64（`EM_AARCH64`）。fixup 名字由 mlirformat 的 aarch64 方言给出；PC 基准是指令起点，r_offset 为指令偏移；`abs64` / `abs32` 用于数据节。

use super::arch::lookup;
use super::{ElfArch, ElfReloc};
use crate::{CallFrame, Reloc, SectionKind, TargetError};

/// AArch64（小端；`big_endian` 为 aarch64_be）
#[derive(Debug, Clone, Copy, Default)]
pub struct Aarch64 {
    big_endian: bool,
}

impl Aarch64 {
    /// 小端 AArch64
    pub fn new() -> Self {
        Self::default()
    }

    /// 大端 AArch64（aarch64_be）
    pub fn big_endian() -> Self {
        Self { big_endian: true }
    }
}

/// fixup 名字 → `R_AARCH64_*`
pub(super) const RELOCS: &[(&str, u32)] = &[
    ("abs64", 257),        // R_AARCH64_ABS64（数据）
    ("abs32", 258),        // R_AARCH64_ABS32（数据）
    ("prel32", 261),       // R_AARCH64_PREL32（数据，`.eh_frame` 的 PC 相对地址）
    ("ld_lo19", 273),      // R_AARCH64_LD_PREL_LO19
    ("adr_lo21", 274),     // R_AARCH64_ADR_PREL_LO21
    ("adrp_page21", 275),  // R_AARCH64_ADR_PREL_PG_HI21
    ("add_lo12", 277),     // R_AARCH64_ADD_ABS_LO12_NC
    ("ldst8_lo12", 278),   // R_AARCH64_LDST8_ABS_LO12_NC
    ("test_br14", 279),    // R_AARCH64_TSTBR14
    ("cond_br19", 280),    // R_AARCH64_CONDBR19
    ("branch26", 282),     // R_AARCH64_JUMP26
    ("call26", 283),       // R_AARCH64_CALL26
    ("ldst16_lo12", 284),  // R_AARCH64_LDST16_ABS_LO12_NC
    ("ldst32_lo12", 285),  // R_AARCH64_LDST32_ABS_LO12_NC
    ("ldst64_lo12", 286),  // R_AARCH64_LDST64_ABS_LO12_NC
    ("ldst128_lo12", 299), // R_AARCH64_LDST128_ABS_LO12_NC
    ("tprel_hi12", 549),    // R_AARCH64_TLSLE_ADD_TPREL_HI12
    ("tprel_lo12_nc", 551), // R_AARCH64_TLSLE_ADD_TPREL_LO12_NC
];

impl ElfArch for Aarch64 {
    fn machine(&self) -> u16 {
        183
    }

    fn class64(&self) -> bool {
        true
    }

    fn big_endian(&self) -> bool {
        self.big_endian
    }

    fn function_align(&self) -> u64 {
        4
    }

    /// AAPCS64 DWARF：返回地址在 x30，进入时 CFA = sp
    fn call_frame(&self) -> Option<CallFrame> {
        Some(CallFrame { code_align: 4, data_align: -8, ra_column: 30, cfa_reg: 31, cfa_offset: 0, ra_saved: None })
    }

    /// 代码节 `$x`、数据节 `$d`（AAELF64 的映射符号）
    fn mapping_symbol(&self, kind: SectionKind) -> Option<String> {
        Some(if kind == SectionKind::Text { "$x" } else { "$d" }.into())
    }

    fn relocs(&self, r: &Reloc) -> Result<Vec<ElfReloc>, TargetError> {
        let r_type = lookup("aarch64", RELOCS, r)?;
        Ok(vec![ElfReloc {
            offset: r.insn,
            r_type,
            addend: r.addend,
            symbol: true,
            size: if r.fixup == "abs64" { 8 } else { 4 },
        }])
    }
}
