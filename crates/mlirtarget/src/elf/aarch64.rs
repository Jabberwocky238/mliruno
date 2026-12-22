//! AArch64（`EM_AARCH64`）。fixup 名字由 mlirformat 的 aarch64 方言给出；PC 基准是指令起点，r_offset 为指令偏移；`abs64` / `abs32` 用于数据节。

use mlirformat::FixupKind;
#[cfg(feature = "dialect-aarch64")]
use mlirformat::dialects::aarch64::Aarch64Fixups;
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

/// fixup 种类 → `R_AARCH64_*`
pub(super) const RELOCS: &[(FixupKind, u32)] = &[
    (FixupKind::ABS64, 257),        // R_AARCH64_ABS64（数据）
    (FixupKind::ABS32, 258),        // R_AARCH64_ABS32（数据）
    (FixupKind::PREL32, 261),       // R_AARCH64_PREL32（数据，`.eh_frame` 的 PC 相对地址）
    #[cfg(feature = "dialect-aarch64")]
    (Aarch64Fixups::LD_LO19, 273),      // R_AARCH64_LD_PREL_LO19
    #[cfg(feature = "dialect-aarch64")]
    (Aarch64Fixups::ADR_LO21, 274),     // R_AARCH64_ADR_PREL_LO21
    #[cfg(feature = "dialect-aarch64")]
    (Aarch64Fixups::ADRP_PAGE21, 275),  // R_AARCH64_ADR_PREL_PG_HI21
    #[cfg(feature = "dialect-aarch64")]
    (Aarch64Fixups::ADD_LO12, 277),     // R_AARCH64_ADD_ABS_LO12_NC
    #[cfg(feature = "dialect-aarch64")]
    (Aarch64Fixups::LDST8_LO12, 278),   // R_AARCH64_LDST8_ABS_LO12_NC
    #[cfg(feature = "dialect-aarch64")]
    (Aarch64Fixups::TEST_BR14, 279),    // R_AARCH64_TSTBR14
    #[cfg(feature = "dialect-aarch64")]
    (Aarch64Fixups::COND_BR19, 280),    // R_AARCH64_CONDBR19
    #[cfg(feature = "dialect-aarch64")]
    (Aarch64Fixups::BRANCH26, 282),     // R_AARCH64_JUMP26
    #[cfg(feature = "dialect-aarch64")]
    (Aarch64Fixups::CALL26, 283),       // R_AARCH64_CALL26
    #[cfg(feature = "dialect-aarch64")]
    (Aarch64Fixups::LDST16_LO12, 284),  // R_AARCH64_LDST16_ABS_LO12_NC
    #[cfg(feature = "dialect-aarch64")]
    (Aarch64Fixups::LDST32_LO12, 285),  // R_AARCH64_LDST32_ABS_LO12_NC
    #[cfg(feature = "dialect-aarch64")]
    (Aarch64Fixups::LDST64_LO12, 286),  // R_AARCH64_LDST64_ABS_LO12_NC
    #[cfg(feature = "dialect-aarch64")]
    (Aarch64Fixups::LDST128_LO12, 299), // R_AARCH64_LDST128_ABS_LO12_NC
    #[cfg(feature = "dialect-aarch64")]
    (Aarch64Fixups::TPREL_HI12, 549),    // R_AARCH64_TLSLE_ADD_TPREL_HI12
    #[cfg(feature = "dialect-aarch64")]
    (Aarch64Fixups::TPREL_LO12_NC, 551), // R_AARCH64_TLSLE_ADD_TPREL_LO12_NC
];

impl Aarch64 {
    /// ELF 机器号（`e_machine`）
    pub(crate) const EM: u16 = 183;
}

impl ElfArch for Aarch64 {
    fn machine(&self) -> u16 {
        Self::EM
    }

    fn class64(&self) -> bool {
        true
    }

    fn big_endian(&self) -> bool {
        self.big_endian
    }

    /// 函数起点 16 字节对齐（同 LLVM AArch64 的 PrefFunctionAlignment）：原来只按 4 字节，别处函数增减几条指令就让后面所有函数的
    /// 热环在缓存行里换位置，A/B 单项跟着飘 ±5%（第五十七轮 udiv / sdiv_const、bswap、sext_zext 指令逐条相同却慢 4–5%：整体前移 20 字节）
    fn function_align(&self) -> u64 {
        16
    }

    /// 最内层环头 16 字节对齐、最多填 8 字节（LLVM AArch64Subtarget：CortexA510 / A520 的 PrefLoopAlignment = 16、
    /// MaxBytesForLoopAlignment = 8；调度模型取的就是 A510）
    fn loop_align(&self) -> (u64, u64) {
        (16, 8)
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
        Ok(vec![ElfReloc::new(r.insn, r_type, r.addend, if r.fixup == FixupKind::ABS64 { 8 } else { 4 })])
    }
}
