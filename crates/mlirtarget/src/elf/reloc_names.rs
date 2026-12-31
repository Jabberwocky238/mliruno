//! ELF 重定位类型的名字（`R_*`），按机器号查；写出器的 fixup 表与读取方（readelf）共用。

use super::{Aarch64, I386, Riscv, X86_64};

const EM_386: u16 = I386::EM;
const EM_X86_64: u16 = X86_64::EM;
const EM_AARCH64: u16 = Aarch64::EM;
const EM_RISCV: u16 = Riscv::EM;

/// 机器号 `machine` 上重定位类型 `r_type` 的名字；不认识时为 `None`
pub fn reloc_name(machine: u16, r_type: u32) -> Option<&'static str> {
    let t = r_type;
    let s = match machine {
        EM_AARCH64 => match t {
            0 => "R_AARCH64_NONE",
            257 => "R_AARCH64_ABS64",
            258 => "R_AARCH64_ABS32",
            259 => "R_AARCH64_ABS16",
            260 => "R_AARCH64_PREL64",
            261 => "R_AARCH64_PREL32",
            262 => "R_AARCH64_PREL16",
            263 => "R_AARCH64_MOVW_UABS_G0",
            264 => "R_AARCH64_MOVW_UABS_G0_NC",
            265 => "R_AARCH64_MOVW_UABS_G1",
            266 => "R_AARCH64_MOVW_UABS_G1_NC",
            267 => "R_AARCH64_MOVW_UABS_G2",
            268 => "R_AARCH64_MOVW_UABS_G2_NC",
            269 => "R_AARCH64_MOVW_UABS_G3",
            273 => "R_AARCH64_LD_PREL_LO19",
            274 => "R_AARCH64_ADR_PREL_LO21",
            275 => "R_AARCH64_ADR_PREL_PG_HI21",
            276 => "R_AARCH64_ADR_PREL_PG_HI21_NC",
            277 => "R_AARCH64_ADD_ABS_LO12_NC",
            278 => "R_AARCH64_LDST8_ABS_LO12_NC",
            279 => "R_AARCH64_TSTBR14",
            280 => "R_AARCH64_CONDBR19",
            282 => "R_AARCH64_JUMP26",
            283 => "R_AARCH64_CALL26",
            284 => "R_AARCH64_LDST16_ABS_LO12_NC",
            285 => "R_AARCH64_LDST32_ABS_LO12_NC",
            286 => "R_AARCH64_LDST64_ABS_LO12_NC",
            299 => "R_AARCH64_LDST128_ABS_LO12_NC",
            311 => "R_AARCH64_ADR_GOT_PAGE",
            312 => "R_AARCH64_LD64_GOT_LO12_NC",
            549 => "R_AARCH64_TLSLE_ADD_TPREL_HI12",
            550 => "R_AARCH64_TLSLE_ADD_TPREL_LO12",
            551 => "R_AARCH64_TLSLE_ADD_TPREL_LO12_NC",
            1024 => "R_AARCH64_COPY",
            1025 => "R_AARCH64_GLOB_DAT",
            1026 => "R_AARCH64_JUMP_SLOT",
            1027 => "R_AARCH64_RELATIVE",
            _ => "",
        },
        EM_X86_64 => match t {
            0 => "R_X86_64_NONE",
            1 => "R_X86_64_64",
            2 => "R_X86_64_PC32",
            3 => "R_X86_64_GOT32",
            4 => "R_X86_64_PLT32",
            5 => "R_X86_64_COPY",
            6 => "R_X86_64_GLOB_DAT",
            7 => "R_X86_64_JUMP_SLOT",
            8 => "R_X86_64_RELATIVE",
            9 => "R_X86_64_GOTPCREL",
            10 => "R_X86_64_32",
            11 => "R_X86_64_32S",
            12 => "R_X86_64_16",
            13 => "R_X86_64_PC16",
            14 => "R_X86_64_8",
            15 => "R_X86_64_PC8",
            23 => "R_X86_64_TPOFF32",
            24 => "R_X86_64_PC64",
            41 => "R_X86_64_GOTPCRELX",
            42 => "R_X86_64_REX_GOTPCRELX",
            _ => "",
        },
        EM_386 => match t {
            0 => "R_386_NONE",
            1 => "R_386_32",
            2 => "R_386_PC32",
            3 => "R_386_GOT32",
            4 => "R_386_PLT32",
            5 => "R_386_COPY",
            6 => "R_386_GLOB_DAT",
            7 => "R_386_JUMP_SLOT",
            8 => "R_386_RELATIVE",
            9 => "R_386_GOTOFF",
            10 => "R_386_GOTPC",
            20 => "R_386_16",
            21 => "R_386_PC16",
            22 => "R_386_8",
            23 => "R_386_PC8",
            43 => "R_386_GOT32X",
            _ => "",
        },
        EM_RISCV => match t {
            0 => "R_RISCV_NONE",
            1 => "R_RISCV_32",
            2 => "R_RISCV_64",
            3 => "R_RISCV_RELATIVE",
            4 => "R_RISCV_COPY",
            5 => "R_RISCV_JUMP_SLOT",
            16 => "R_RISCV_BRANCH",
            17 => "R_RISCV_JAL",
            18 => "R_RISCV_CALL",
            19 => "R_RISCV_CALL_PLT",
            20 => "R_RISCV_GOT_HI20",
            23 => "R_RISCV_PCREL_HI20",
            24 => "R_RISCV_PCREL_LO12_I",
            25 => "R_RISCV_PCREL_LO12_S",
            26 => "R_RISCV_HI20",
            27 => "R_RISCV_LO12_I",
            28 => "R_RISCV_LO12_S",
            29 => "R_RISCV_TPREL_HI20",
            30 => "R_RISCV_TPREL_LO12_I",
            31 => "R_RISCV_TPREL_LO12_S",
            33 => "R_RISCV_ADD8",
            34 => "R_RISCV_ADD16",
            35 => "R_RISCV_ADD32",
            36 => "R_RISCV_ADD64",
            37 => "R_RISCV_SUB8",
            38 => "R_RISCV_SUB16",
            39 => "R_RISCV_SUB32",
            40 => "R_RISCV_SUB64",
            43 => "R_RISCV_ALIGN",
            44 => "R_RISCV_RVC_BRANCH",
            45 => "R_RISCV_RVC_JUMP",
            51 => "R_RISCV_RELAX",
            52 => "R_RISCV_SUB6",
            53 => "R_RISCV_SET6",
            54 => "R_RISCV_SET8",
            55 => "R_RISCV_SET16",
            56 => "R_RISCV_SET32",
            57 => "R_RISCV_32_PCREL",
            _ => "",
        },
        _ => "",
    };
    if s.is_empty() { None } else { Some(s) }
}

#[cfg(test)]
mod tests {
    use crate::elf::{aarch64, riscv, x86};
    use super::*;
    use crate::ElfArch;

    /// 写出器用到的每个重定位类型都有名字
    #[test]
    fn fixup_tables_have_names() {
        fn machine(a: &impl ElfArch) -> u16 {
            a.machine()
        }
        for &(_, t) in aarch64::RELOCS {
            assert!(reloc_name(machine(&aarch64::Aarch64::default()), t).is_some(), "aarch64 {t}");
        }
        for t in riscv::RELOCS.iter().map(|&(_, t)| t).chain([riscv::R_RISCV_RELAX]) {
            assert!(reloc_name(machine(&riscv::Riscv::rv64gc()), t).is_some(), "riscv {t}");
        }
        for &(_, t, _, _) in x86::X86_64_RELOCS {
            assert!(reloc_name(machine(&x86::X86_64), t).is_some(), "x86_64 {t}");
        }
        for &(_, t, _, _) in x86::I386_RELOCS {
            assert!(reloc_name(machine(&x86::I386), t).is_some(), "i386 {t}");
        }
        assert_eq!(reloc_name(EM_AARCH64, 283), Some("R_AARCH64_CALL26"));
        assert_eq!(reloc_name(EM_386, 9999), None);
    }
}
