//! 各架构在 JIT 里的差异：入口桩 / 跳板的编码、陷阱指令、哪些重定位是调用

use alloc::vec::Vec;

/// 代码缓存所在的架构（由 ELF 机器号定）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Host {
    Aarch64,
    Riscv64,
    X86_64,
}

const EM_X86_64: u16 = 62;
const EM_AARCH64: u16 = 183;
const EM_RISCV: u16 = 243;

impl Host {
    /// ELF 机器号对应的架构（只支持 64 位）
    pub(super) fn of(machine: u16, class64: bool) -> Option<Self> {
        match (machine, class64) {
            (EM_AARCH64, true) => Some(Self::Aarch64),
            (EM_RISCV, true) => Some(Self::Riscv64),
            (EM_X86_64, true) => Some(Self::X86_64),
            _ => None,
        }
    }

    /// 本进程跑在这种架构上（只有这时装进去的代码能执行）
    pub(super) fn is_native(self) -> bool {
        match self {
            Self::Aarch64 => cfg!(target_arch = "aarch64"),
            Self::Riscv64 => cfg!(target_arch = "riscv64"),
            Self::X86_64 => cfg!(target_arch = "x86_64"),
        }
    }

    /// 入口桩 / 跳板的字节数（按 16 对齐）与其中 8 字节目标槽的偏移
    pub(super) fn stub_layout(self) -> (usize, usize) {
        match self {
            Self::Aarch64 | Self::X86_64 => (16, 8),
            Self::Riscv64 => (32, 16),
        }
    }

    /// 入口桩：从自己的槽里取目标地址跳过去（槽紧跟在指令后）
    pub(super) fn stub(self, target: u64) -> Vec<u8> {
        let (len, slot) = self.stub_layout();
        let mut b = Vec::with_capacity(len);
        match self {
            // ldr x16, #8；br x16
            Self::Aarch64 => [0x5800_0050u32, 0xD61F_0200].iter().for_each(|w| b.extend_from_slice(&w.to_le_bytes())),
            // auipc t1, 0；ld t1, 16(t1)；jr t1；nop
            Self::Riscv64 => [0x0000_0317u32, 0x0103_3303, 0x0003_0067, 0x0000_0013].iter().for_each(|w| b.extend_from_slice(&w.to_le_bytes())),
            // jmp [rip + 2]；int3 填到槽
            Self::X86_64 => b.extend_from_slice(&[0xFF, 0x25, 0x02, 0x00, 0x00, 0x00, 0xCC, 0xCC]),
        }
        debug_assert_eq!(b.len(), slot);
        b.extend_from_slice(&target.to_le_bytes());
        b.resize(len, 0);
        b
    }

    /// 用陷阱指令填满 `n` 字节（残留的跳转立刻崩，而不是乱跑）
    pub(super) fn trap(self, n: usize) -> Vec<u8> {
        let word: &[u8] = match self {
            // brk #0
            Self::Aarch64 => &[0x00, 0x00, 0x20, 0xD4],
            // ebreak
            Self::Riscv64 => &[0x73, 0x00, 0x10, 0x00],
            // int3
            Self::X86_64 => &[0xCC],
        };
        word.iter().copied().cycle().take(n).collect()
    }

    /// 这种重定位是函数调用（目标在宿主进程里时改经跳板，够不着也能调）
    pub(super) fn is_call(self, r_type: u32) -> bool {
        match self {
            // R_AARCH64_JUMP26 / CALL26
            Self::Aarch64 => matches!(r_type, 282 | 283),
            // R_RISCV_JAL / CALL / CALL_PLT
            Self::Riscv64 => matches!(r_type, 17..=19),
            // R_X86_64_PLT32
            Self::X86_64 => r_type == 4,
        }
    }
}
