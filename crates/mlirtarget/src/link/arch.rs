//! 架构在链接时的差异：页大小、缺省装载地址，以及每种 ELF 重定位怎样算值、怎样填进指令 / 数据

use core::fmt::Display;

use crate::Arch;
use crate::ElfArch;

/// 算一条重定位时用到的量（地址都是最终的虚拟地址）
#[derive(Debug, Clone, Copy)]
pub struct RelocValue {
    /// 被改的位置（P）
    pub(crate) place: u64,
    /// 符号地址（S）；未定义的弱符号为 0
    pub(crate) symbol: u64,
    /// addend（A）
    pub(crate) addend: i64,
    /// 符号的 GOT 槽地址（只在 [`LinkArch::uses_got`] 的重定位上有）
    pub(crate) got_slot: u64,
    /// `_GLOBAL_OFFSET_TABLE_`（x86 为 `.got.plt` 的起点，其余为 `.got` 的起点）
    pub(crate) got: u64,
    /// 符号是未定义的弱符号
    pub(crate) undefined_weak: bool,
    /// 配对的高位部分算出的值（RISC-V `pcrel_lo12` 取它的低 12 位）
    pub(crate) hi: i64,
    /// 线程局部符号相对线程指针的偏移（lld 的 `getTlsTpOffset`，不含 A；别的符号为 0）。线程局部符号的
    /// [`symbol`](Self::symbol) 是它在 `PT_TLS` 里的偏移（同 lld 的 `getVA`）
    pub(crate) tp: i64,
    /// 链接松弛开着（只影响套用时顺手做的指令改写，如 AArch64 的 `TLSLE_ADD_TPREL_HI12` → `nop`）
    pub(crate) relax: bool,
}

impl RelocValue {
    /// 被改的位置（P）
    pub fn place(&self) -> u64 {
        self.place
    }

    /// 符号地址（S）；未定义的弱符号为 0
    pub fn symbol(&self) -> u64 {
        self.symbol
    }

    /// addend（A）
    pub fn addend(&self) -> i64 {
        self.addend
    }

    /// 符号的 GOT 槽地址
    pub fn got_slot(&self) -> u64 {
        self.got_slot
    }

    /// `_GLOBAL_OFFSET_TABLE_`
    pub fn got(&self) -> u64 {
        self.got
    }

    /// 符号是未定义的弱符号
    pub fn undefined_weak(&self) -> bool {
        self.undefined_weak
    }

    /// 配对的高位部分算出的值
    pub fn hi(&self) -> i64 {
        self.hi
    }

    /// 线程局部符号相对线程指针的偏移（不含 A）
    pub fn tp(&self) -> i64 {
        self.tp
    }

    /// 链接松弛开着
    pub fn relax(&self) -> bool {
        self.relax
    }

    /// S + A
    pub fn sa(&self) -> i64 {
        (self.symbol as i64).wrapping_add(self.addend)
    }

    /// S + A − P
    pub fn pc(&self) -> i64 {
        self.sa().wrapping_sub(self.place as i64)
    }

    /// 相对线程指针的偏移 + A（lld 的 `R_TPREL`）
    pub fn tpa(&self) -> i64 {
        self.tp.wrapping_add(self.addend)
    }

    /// GOT 槽 + A − P（lld 的 `R_GOT_PC`）
    pub fn got_pc(&self) -> i64 {
        (self.got_slot as i64).wrapping_add(self.addend).wrapping_sub(self.place as i64)
    }
}

/// 线程局部存储段（`PT_TLS`）
#[derive(Debug, Clone, Copy, Default)]
pub struct TlsBlock {
    pub(crate) addr: u64,
    pub(crate) memsz: u64,
    pub(crate) align: u64,
}

/// 只读：外部 crate 实现 [`LinkArch::tp_offset`] 时用
impl TlsBlock {
    /// 起点
    pub fn addr(&self) -> u64 {
        self.addr
    }

    /// 内存大小
    pub fn memsz(&self) -> u64 {
        self.memsz
    }

    /// 对齐
    pub fn align(&self) -> u64 {
        self.align
    }
}

/// 静态可执行文件里，TLS 重定位要的 GOT 项（lld 的 `NEEDS_TLSGD` / `NEEDS_TLSIE`）
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum TlsGot {
    /// 两槽：模块号 1、相对模块 TLS 块的偏移（General Dynamic 没有松弛的架构）
    Gd,
    /// 一槽：相对线程指针的偏移（Initial Exec 没有松弛的架构）
    Ie,
}

/// 一种架构在静态链接时的差异
pub trait LinkArch: ElfArch {
    /// 段对齐（最大页大小）
    fn page_size(&self) -> u64 {
        0x1000
    }
    /// 缺省的装载地址
    fn base_address(&self) -> u64 {
        0x40_0000
    }
    /// 这种重定位要符号的 GOT 槽
    fn uses_got(&self, r_type: u32) -> bool;
    /// 这种重定位相对 `_GLOBAL_OFFSET_TABLE_`（要有它所在的节；lld 的 `hasGotPltOffRel` / `hasGotOffRel`）
    fn uses_got_base(&self, r_type: u32) -> bool {
        let _ = r_type;
        false
    }
    /// `.got` 开头保留的槽数（lld 的 `gotHeaderEntriesNum`）
    fn got_header(&self) -> u64 {
        0
    }
    /// `_GLOBAL_OFFSET_TABLE_` 在 `.got.plt` 开头（lld 的 `gotBaseSymInGotPlt`，x86），否则在 `.got` 开头
    fn got_base_in_got_plt(&self) -> bool {
        false
    }
    /// 链接器在可执行节的空隙里填的字节（lld 的 `trapInstr`）
    fn trap_fill(&self) -> u8 {
        0
    }
    /// 线程局部符号相对线程指针的偏移（lld 的 `getTlsTpOffset`）：`off` 是它在 `PT_TLS` 里的偏移。缺省为没有间隙的
    /// Variant 1（RISC-V：线程指针指向 TLS 块，块的起点与 `p_vaddr` 模 `p_align` 同余）
    fn tp_offset(&self, off: u64, tls: &TlsBlock) -> i64 {
        off.wrapping_add(tls.addr & (tls.align.max(1) - 1)) as i64
    }
    /// 这种 TLS 重定位在静态可执行文件里要 GOT 项（只有不做 TLS 松弛的架构，如 RISC-V 的 IE / GD）
    fn tls_got(&self, r_type: u32) -> Option<TlsGot> {
        let _ = r_type;
        None
    }
    /// TLS 松弛把这条与紧跟的下一条（对 `__tls_get_addr` 的调用）一起改写，下一条不再套用（x86 的 GD / LD → LE）
    fn skips_next(&self, r_type: u32) -> bool {
        let _ = r_type;
        false
    }
    /// 相对模块 TLS 块的偏移（DTPREL）的偏置：GD 槽里放 `off − dtp_offset`（RISC-V 0x800，同 lld 的 `dtpOffset`）
    fn dtp_offset(&self) -> u64 {
        0
    }
    /// 这种重定位是"配对的高位部分"：返回它的值，供引用它的低位部分使用（RISC-V `pcrel_hi20` / `got_hi20`）
    fn hi_value(&self, r_type: u32, v: &RelocValue) -> Option<i64> {
        let _ = (r_type, v);
        None
    }
    /// 这种重定位是"配对的低位部分"：符号指向高位部分所在的指令，值取 [`RelocValue::hi`]
    fn is_lo_part(&self, r_type: u32) -> bool {
        let _ = r_type;
        false
    }
    /// REL 格式下写在节内容 `data[at..]` 里的 addend
    fn implicit_addend(&self, r_type: u32, data: &[u8], at: usize) -> i64 {
        let _ = (r_type, data, at);
        0
    }
    /// 把重定位填进输出节内容 `data` 的 `at` 处；值越界、不认识的类型返回错误说明
    fn apply(&self, r_type: u32, v: &RelocValue, data: &mut [u8], at: usize) -> Result<(), String>;

    /// 链接时做 AArch64 的 ADRP 松弛（同 lld：`adrp` + `add` / `ldr` 成对改写）
    fn adrp_relax(&self) -> bool {
        false
    }

    /// 链接时做 GOT 松弛（x86-64 的 `GOTPCRELX` 改成直接取址）
    fn got_relax(&self) -> bool {
        false
    }

    /// 链接器松弛（RISC-V 的 `R_RISCV_RELAX`：逐轮缩短调用、删字节）
    fn linker_relax(&self) -> bool {
        false
    }

    /// 合并各输入的 `.riscv.attributes`
    fn riscv_attributes(&self) -> bool {
        false
    }

    /// 这种重定位是函数调用（JIT 里目标在宿主进程时改经跳板，够不着也能调）
    fn is_call(&self, r_type: u32) -> bool {
        let _ = r_type;
        false
    }

    /// JIT 装入目标文件时跳过的重定位（只作标记、不用套用的，如 RISC-V 的 `NONE` / `ALIGN` / `RELAX`）
    fn jit_ignored(&self) -> &[u32] {
        &[]
    }
}

impl LinkArch for Arch {
    fn page_size(&self) -> u64 {
        match self {
            Self::Aarch64(a) => a.page_size(),
            Self::X86_64(a) => a.page_size(),
            Self::I386(a) => a.page_size(),
            Self::Riscv(a) => a.page_size(),
        }
    }

    fn base_address(&self) -> u64 {
        match self {
            Self::Aarch64(a) => a.base_address(),
            Self::X86_64(a) => a.base_address(),
            Self::I386(a) => a.base_address(),
            Self::Riscv(a) => a.base_address(),
        }
    }

    fn uses_got(&self, r_type: u32) -> bool {
        match self {
            Self::Aarch64(a) => a.uses_got(r_type),
            Self::X86_64(a) => a.uses_got(r_type),
            Self::I386(a) => a.uses_got(r_type),
            Self::Riscv(a) => a.uses_got(r_type),
        }
    }

    fn uses_got_base(&self, r_type: u32) -> bool {
        match self {
            Self::Aarch64(a) => a.uses_got_base(r_type),
            Self::X86_64(a) => a.uses_got_base(r_type),
            Self::I386(a) => a.uses_got_base(r_type),
            Self::Riscv(a) => a.uses_got_base(r_type),
        }
    }

    fn got_header(&self) -> u64 {
        match self {
            Self::Aarch64(a) => a.got_header(),
            Self::X86_64(a) => a.got_header(),
            Self::I386(a) => a.got_header(),
            Self::Riscv(a) => a.got_header(),
        }
    }

    fn got_base_in_got_plt(&self) -> bool {
        match self {
            Self::Aarch64(a) => a.got_base_in_got_plt(),
            Self::X86_64(a) => a.got_base_in_got_plt(),
            Self::I386(a) => a.got_base_in_got_plt(),
            Self::Riscv(a) => a.got_base_in_got_plt(),
        }
    }

    fn trap_fill(&self) -> u8 {
        match self {
            Self::Aarch64(a) => a.trap_fill(),
            Self::X86_64(a) => a.trap_fill(),
            Self::I386(a) => a.trap_fill(),
            Self::Riscv(a) => a.trap_fill(),
        }
    }

    fn tp_offset(&self, off: u64, tls: &TlsBlock) -> i64 {
        match self {
            Self::Aarch64(a) => a.tp_offset(off, tls),
            Self::X86_64(a) => a.tp_offset(off, tls),
            Self::I386(a) => a.tp_offset(off, tls),
            Self::Riscv(a) => a.tp_offset(off, tls),
        }
    }

    fn tls_got(&self, r_type: u32) -> Option<TlsGot> {
        match self {
            Self::Aarch64(a) => a.tls_got(r_type),
            Self::X86_64(a) => a.tls_got(r_type),
            Self::I386(a) => a.tls_got(r_type),
            Self::Riscv(a) => a.tls_got(r_type),
        }
    }

    fn skips_next(&self, r_type: u32) -> bool {
        match self {
            Self::Aarch64(a) => a.skips_next(r_type),
            Self::X86_64(a) => a.skips_next(r_type),
            Self::I386(a) => a.skips_next(r_type),
            Self::Riscv(a) => a.skips_next(r_type),
        }
    }

    fn dtp_offset(&self) -> u64 {
        match self {
            Self::Aarch64(a) => a.dtp_offset(),
            Self::X86_64(a) => a.dtp_offset(),
            Self::I386(a) => a.dtp_offset(),
            Self::Riscv(a) => a.dtp_offset(),
        }
    }

    fn hi_value(&self, r_type: u32, v: &RelocValue) -> Option<i64> {
        match self {
            Self::Aarch64(a) => a.hi_value(r_type, v),
            Self::X86_64(a) => a.hi_value(r_type, v),
            Self::I386(a) => a.hi_value(r_type, v),
            Self::Riscv(a) => a.hi_value(r_type, v),
        }
    }

    fn is_lo_part(&self, r_type: u32) -> bool {
        match self {
            Self::Aarch64(a) => a.is_lo_part(r_type),
            Self::X86_64(a) => a.is_lo_part(r_type),
            Self::I386(a) => a.is_lo_part(r_type),
            Self::Riscv(a) => a.is_lo_part(r_type),
        }
    }

    fn implicit_addend(&self, r_type: u32, data: &[u8], at: usize) -> i64 {
        match self {
            Self::Aarch64(a) => a.implicit_addend(r_type, data, at),
            Self::X86_64(a) => a.implicit_addend(r_type, data, at),
            Self::I386(a) => a.implicit_addend(r_type, data, at),
            Self::Riscv(a) => a.implicit_addend(r_type, data, at),
        }
    }

    fn apply(&self, r_type: u32, v: &RelocValue, data: &mut [u8], at: usize) -> Result<(), String> {
        match self {
            Self::Aarch64(a) => a.apply(r_type, v, data, at),
            Self::X86_64(a) => a.apply(r_type, v, data, at),
            Self::I386(a) => a.apply(r_type, v, data, at),
            Self::Riscv(a) => a.apply(r_type, v, data, at),
        }
    }

    fn adrp_relax(&self) -> bool {
        match self {
            Self::Aarch64(a) => a.adrp_relax(),
            Self::X86_64(a) => a.adrp_relax(),
            Self::I386(a) => a.adrp_relax(),
            Self::Riscv(a) => a.adrp_relax(),
        }
    }

    fn got_relax(&self) -> bool {
        match self {
            Self::Aarch64(a) => a.got_relax(),
            Self::X86_64(a) => a.got_relax(),
            Self::I386(a) => a.got_relax(),
            Self::Riscv(a) => a.got_relax(),
        }
    }

    fn linker_relax(&self) -> bool {
        match self {
            Self::Aarch64(a) => a.linker_relax(),
            Self::X86_64(a) => a.linker_relax(),
            Self::I386(a) => a.linker_relax(),
            Self::Riscv(a) => a.linker_relax(),
        }
    }

    fn riscv_attributes(&self) -> bool {
        match self {
            Self::Aarch64(a) => a.riscv_attributes(),
            Self::X86_64(a) => a.riscv_attributes(),
            Self::I386(a) => a.riscv_attributes(),
            Self::Riscv(a) => a.riscv_attributes(),
        }
    }

    fn is_call(&self, r_type: u32) -> bool {
        match self {
            Self::Aarch64(a) => a.is_call(r_type),
            Self::X86_64(a) => a.is_call(r_type),
            Self::I386(a) => a.is_call(r_type),
            Self::Riscv(a) => a.is_call(r_type),
        }
    }

    fn jit_ignored(&self) -> &[u32] {
        match self {
            Self::Aarch64(a) => a.jit_ignored(),
            Self::X86_64(a) => a.jit_ignored(),
            Self::I386(a) => a.jit_ignored(),
            Self::Riscv(a) => a.jit_ignored(),
        }
    }
}

// ---- 填写用的小工具（小端） ----

pub(super) fn get(data: &[u8], at: usize, n: usize) -> Result<u64, String> {
    let b = data.get(at..at + n).ok_or("重定位位置越过节末尾")?;
    Ok(b.iter().rev().fold(0u64, |v, &x| v << 8 | u64::from(x)))
}

pub(super) fn put(data: &mut [u8], at: usize, n: usize, v: u64) -> Result<(), String> {
    let b = data.get_mut(at..at + n).ok_or("重定位位置越过节末尾")?;
    for (i, x) in b.iter_mut().enumerate() {
        *x = (v >> (8 * i)) as u8;
    }
    Ok(())
}

/// 32 位指令字：把 `f` 作用于原值后写回
pub(super) fn insn(data: &mut [u8], at: usize, f: impl FnOnce(u32) -> u32) -> Result<(), String> {
    let w = get(data, at, 4)? as u32;
    put(data, at, 4, u64::from(f(w)))
}

/// 报错里的重定位名：前缀加名字，报错时才拼（每条重定位都要造一个，不能先分配字符串）
pub(super) struct RelocName<'a>(pub(super) &'a str, pub(super) &'a str);

impl Display for RelocName<'_> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{}{}", self.0, self.1)
    }
}

/// `v` 是 `bits` 位有符号数
pub(super) fn check_signed(v: i64, bits: u32, what: &(impl Display + ?Sized)) -> Result<(), String> {
    let lim = 1i64 << (bits - 1);
    if (-lim..lim).contains(&v) { Ok(()) } else { Err(format!("{what}：值 {v:#x} 超出 {bits} 位有符号范围")) }
}

/// `v` 放得进 `bits` 位（有符号或无符号都行，数据重定位用）
pub(super) fn check_either(v: i64, bits: u32, what: &(impl Display + ?Sized)) -> Result<(), String> {
    if (-(1i64 << (bits - 1))..(1i64 << bits)).contains(&v) { Ok(()) } else { Err(format!("{what}：值 {v:#x} 超出 {bits} 位")) }
}

/// `v` 按 `align` 对齐
pub(super) fn check_align(v: i64, align: i64, what: &(impl Display + ?Sized)) -> Result<(), String> {
    if v % align == 0 { Ok(()) } else { Err(format!("{what}：值 {v:#x} 没有按 {align} 对齐")) }
}
