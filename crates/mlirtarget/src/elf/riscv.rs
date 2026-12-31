//! RISC-V（`EM_RISCV`，RELA）。r_offset 为指令偏移。
//!
//! fixup 名字（riscv 方言照此命名）：`branch`、`jal`、`call`（`auipc`+`jalr` 一对，登记在 `auipc` 上）、
//! `pcrel_hi20`、`pcrel_lo12_i`、`pcrel_lo12_s`（目标是配对 `auipc` 的位置，即 [`RelocTarget::Here`](crate::RelocTarget)）、
//! `hi20`、`lo12_i`、`lo12_s`、`got_hi20`、`rvc_branch`、`rvc_jump`。
//! 开启松弛（linker relaxation）时，可松弛的重定位后面再跟一条 `R_RISCV_RELAX`。
//!
//! 映射符号：代码节 `$x<ISA 串>`（与 LLVM 相同，如 `$xrv64i2p1_c2p0_zca1p0`），数据节 `$d`。ISA 串缺省只由 `e_flags`
//! 推出基础指令集与 C 扩展；其余扩展用 [`Riscv::isa`] 指定。

use mlirformat::FixupKind;
#[cfg(feature = "dialect-riscv")]
use mlirformat::dialects::riscv::RiscvFixups;
use super::arch::lookup;
use super::{ElfArch, ElfReloc};
use crate::{CallFrame, Reloc, SectionKind, TargetError};

/// RISC-V
#[derive(Debug, Clone)]
pub struct Riscv {
    xlen64: bool,
    flags: u32,
    relax: bool,
    /// 映射符号里的 ISA 串；`None` 由 `e_flags` 推出
    isa: Option<String>,
}

impl Riscv {
    /// `e_flags`：带压缩指令（C 扩展）
    pub const RVC: u32 = 0x1;
    /// `e_flags`：浮点 ABI 为单精度
    pub const FLOAT_ABI_SINGLE: u32 = 0x2;
    /// `e_flags`：浮点 ABI 为双精度
    pub const FLOAT_ABI_DOUBLE: u32 = 0x4;
    /// `e_flags`：浮点 ABI 为四精度
    pub const FLOAT_ABI_QUAD: u32 = 0x6;
    /// `e_flags`：RVE
    pub const RVE: u32 = 0x8;

    /// RV64，`flags` 为上面各常量之或；默认不松弛
    pub fn rv64(flags: u32) -> Self {
        Self { xlen64: true, flags, relax: false, isa: None }
    }

    /// RV32
    pub fn rv32(flags: u32) -> Self {
        Self { xlen64: false, flags, relax: false, isa: None }
    }

    /// RV64GC（lp64d）；ISA 串同 LLVM 的 `-march=rv64gc`
    pub fn rv64gc() -> Self {
        Self::rv64(Self::RVC | Self::FLOAT_ABI_DOUBLE)
            .isa("rv64i2p1_m2p0_a2p1_f2p2_d2p2_c2p0_zicsr2p0_zifencei2p0_zmmul1p0_zaamo1p0_zalrsc1p0_zca1p0_zcd1p0")
    }

    /// 指定映射符号里的 ISA 串（LLVM 的写法，如 `rv64i2p1_m2p0_c2p0_zca1p0`）
    pub fn isa(self, isa: impl Into<String>) -> Self {
        Self { isa: Some(isa.into()), ..self }
    }

    /// 映射符号里的 ISA 串
    fn isa_string(&self) -> String {
        if let Some(s) = &self.isa {
            return s.clone();
        }
        let base = if self.flags & Self::RVE != 0 { "e2p0" } else { "i2p1" };
        let mut s = format!("rv{}{base}", if self.xlen64 { 64 } else { 32 });
        if self.flags & Self::RVC != 0 {
            s.push_str("_c2p0_zca1p0");
        }
        s
    }

    /// 开 / 关链接器松弛（附带 `R_RISCV_RELAX`）
    pub fn relax(self, relax: bool) -> Self {
        Self { relax, ..self }
    }
}

/// fixup 种类 → `R_RISCV_*`
pub(super) const RELOCS: &[(FixupKind, u32)] = &[
    (FixupKind::ABS32, 1),         // R_RISCV_32（数据）
    (FixupKind::ABS64, 2),         // R_RISCV_64（数据）
    (FixupKind::PREL32, 57),       // R_RISCV_32_PCREL（数据，`.eh_frame` 的 PC 相对地址）
    #[cfg(feature = "dialect-riscv")]
    (RiscvFixups::BRANCH, 16),       // R_RISCV_BRANCH
    #[cfg(feature = "dialect-riscv")]
    (RiscvFixups::JAL, 17),          // R_RISCV_JAL
    #[cfg(feature = "dialect-riscv")]
    (RiscvFixups::CALL, 19),         // R_RISCV_CALL_PLT
    #[cfg(feature = "dialect-riscv")]
    (RiscvFixups::GOT_HI20, 20),     // R_RISCV_GOT_HI20
    #[cfg(feature = "dialect-riscv")]
    (RiscvFixups::PCREL_HI20, 23),   // R_RISCV_PCREL_HI20
    #[cfg(feature = "dialect-riscv")]
    (RiscvFixups::PCREL_LO12_I, 24), // R_RISCV_PCREL_LO12_I
    #[cfg(feature = "dialect-riscv")]
    (RiscvFixups::PCREL_LO12_S, 25), // R_RISCV_PCREL_LO12_S
    #[cfg(feature = "dialect-riscv")]
    (RiscvFixups::HI20, 26),         // R_RISCV_HI20
    #[cfg(feature = "dialect-riscv")]
    (RiscvFixups::LO12_I, 27),       // R_RISCV_LO12_I
    #[cfg(feature = "dialect-riscv")]
    (RiscvFixups::LO12_S, 28),       // R_RISCV_LO12_S
    #[cfg(feature = "dialect-riscv")]
    (RiscvFixups::TPREL_HI20, 29),   // R_RISCV_TPREL_HI20
    #[cfg(feature = "dialect-riscv")]
    (RiscvFixups::TPREL_LO12_I, 30), // R_RISCV_TPREL_LO12_I
    #[cfg(feature = "dialect-riscv")]
    (RiscvFixups::TPREL_LO12_S, 31), // R_RISCV_TPREL_LO12_S
    #[cfg(feature = "dialect-riscv")]
    (RiscvFixups::RVC_BRANCH, 44),   // R_RISCV_RVC_BRANCH
    #[cfg(feature = "dialect-riscv")]
    (RiscvFixups::RVC_JUMP, 45),     // R_RISCV_RVC_JUMP
];

pub(super) const R_RISCV_RELAX: u32 = 51;

/// 可松弛的重定位类型
fn relaxable(t: u32) -> bool {
    matches!(t, 19 | 20 | 23 | 24 | 25 | 26 | 27 | 28)
}

impl Riscv {
    /// ELF 机器号（`e_machine`）
    pub(crate) const EM: u16 = 243;
}

impl ElfArch for Riscv {
    fn machine(&self) -> u16 {
        Self::EM
    }

    fn class64(&self) -> bool {
        self.xlen64
    }

    fn flags(&self) -> u32 {
        self.flags
    }

    fn function_align(&self) -> u64 {
        if self.flags & Self::RVC != 0 { 2 } else { 4 }
    }

    /// RISC-V DWARF：返回地址在 ra（x1），进入时 CFA = sp（x2）；保存寄存器的偏移按寄存器宽缩放
    fn call_frame(&self) -> Option<CallFrame> {
        Some(CallFrame { code_align: 1, data_align: if self.xlen64 { -8 } else { -4 }, ra_column: 1, cfa_reg: 2, cfa_offset: 0, ra_saved: None })
    }

    fn mapping_symbol(&self, kind: SectionKind) -> Option<String> {
        Some(if kind == SectionKind::Text { format!("$x{}", self.isa_string()) } else { "$d".into() })
    }

    fn relocs(&self, r: &Reloc) -> Result<Vec<ElfReloc>, TargetError> {
        let r_type = lookup("riscv", RELOCS, r)?;
        let mut out = vec![ElfReloc::new(r.insn, r_type, r.addend, 4)];
        if self.relax && relaxable(r_type) {
            out.push(ElfReloc::new(r.insn, R_RISCV_RELAX, 0, 0).without_symbol());
        }
        Ok(out)
    }
}
