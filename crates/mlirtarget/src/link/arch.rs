//! 架构在链接时的差异：页大小、缺省装载地址，以及每种 ELF 重定位怎样算值、怎样填进指令 / 数据

use crate::ElfArch;

/// 算一条重定位时用到的量（地址都是最终的虚拟地址）
#[derive(Debug, Clone, Copy)]
pub struct RelocValue {
    /// 被改的位置（P）
    pub place: u64,
    /// 符号地址（S）；未定义的弱符号为 0
    pub symbol: u64,
    /// addend（A）
    pub addend: i64,
    /// 符号的 GOT 槽地址（只在 [`LinkArch::uses_got`] 的重定位上有）
    pub got_slot: u64,
    /// `_GLOBAL_OFFSET_TABLE_`（x86 为 `.got.plt` 的起点，其余为 `.got` 的起点）
    pub got: u64,
    /// 符号是未定义的弱符号
    pub undefined_weak: bool,
    /// 配对的高位部分算出的值（RISC-V `pcrel_lo12` 取它的低 12 位）
    pub hi: i64,
}

impl RelocValue {
    /// S + A
    pub fn sa(&self) -> i64 {
        (self.symbol as i64).wrapping_add(self.addend)
    }

    /// S + A − P
    pub fn pc(&self) -> i64 {
        self.sa().wrapping_sub(self.place as i64)
    }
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

/// `v` 是 `bits` 位有符号数
pub(super) fn check_signed(v: i64, bits: u32, what: &str) -> Result<(), String> {
    let lim = 1i64 << (bits - 1);
    if (-lim..lim).contains(&v) { Ok(()) } else { Err(format!("{what}：值 {v:#x} 超出 {bits} 位有符号范围")) }
}

/// `v` 放得进 `bits` 位（有符号或无符号都行，数据重定位用）
pub(super) fn check_either(v: i64, bits: u32, what: &str) -> Result<(), String> {
    if (-(1i64 << (bits - 1))..(1i64 << bits)).contains(&v) { Ok(()) } else { Err(format!("{what}：值 {v:#x} 超出 {bits} 位")) }
}

/// `v` 按 `align` 对齐
pub(super) fn check_align(v: i64, align: i64, what: &str) -> Result<(), String> {
    if v % align == 0 { Ok(()) } else { Err(format!("{what}：值 {v:#x} 没有按 {align} 对齐")) }
}
