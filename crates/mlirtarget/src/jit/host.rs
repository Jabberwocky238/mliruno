//! 各架构在 JIT 里的差异：入口桩 / 跳板的编码、陷阱指令（哪些重定位是调用见 [`LinkArch::is_call`](crate::LinkArch::is_call)）

use alloc::vec::Vec;

use crate::{Aarch64, Riscv, X86_64};

/// 代码缓存所在的架构（由 ELF 机器号定）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Host {
    Aarch64,
    Riscv64,
    X86_64,
}


impl Host {
    /// ELF 机器号对应的架构（只支持 64 位）
    pub(super) fn of(machine: u16, class64: bool) -> Option<Self> {
        match (machine, class64) {
            (Aarch64::EM, true) => Some(Self::Aarch64),
            (Riscv::EM, true) => Some(Self::Riscv64),
            (X86_64::EM, true) => Some(Self::X86_64),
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
    pub(super) fn stub(self, target: u64, b: &mut Vec<u8>) {
        let (len, slot) = self.stub_layout();
        let start = b.len();
        match self {
            // ldr x16, #8；br x16
            Self::Aarch64 => [0x5800_0050u32, 0xD61F_0200].iter().for_each(|w| b.extend_from_slice(&w.to_le_bytes())),
            // auipc t1, 0；ld t1, 16(t1)；jr t1；nop
            Self::Riscv64 => [0x0000_0317u32, 0x0103_3303, 0x0003_0067, 0x0000_0013].iter().for_each(|w| b.extend_from_slice(&w.to_le_bytes())),
            // jmp [rip + 2]；int3 填到槽
            Self::X86_64 => b.extend_from_slice(&[0xFF, 0x25, 0x02, 0x00, 0x00, 0x00, 0xCC, 0xCC]),
        }
        debug_assert_eq!(b.len(), start + slot);
        b.extend_from_slice(&target.to_le_bytes());
        b.resize(start + len, 0);
    }

    /// 用陷阱指令填满 `out`（残留的跳转立刻崩，而不是乱跑）
    pub(super) fn fill_trap(self, out: &mut [u8]) {
        let word: &[u8] = match self {
            // brk #0
            Self::Aarch64 => &[0x00, 0x00, 0x20, 0xD4],
            // ebreak
            Self::Riscv64 => &[0x73, 0x00, 0x10, 0x00],
            // int3
            Self::X86_64 => &[0xCC],
        };
        for (o, b) in out.iter_mut().zip(word.iter().copied().cycle()) {
            *o = b;
        }
    }
}
