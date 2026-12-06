//! 寄存器类型：通用寄存器 `!x86.r8` / `!x86.r16` / `!x86.r32` / `!x86.r64`（虚拟），`!x86.r64<3>`（物理，即 rbx）；
//! 条件标志 `!x86.eflags`。
//!
//! 寄存器放在值的类型上（SPEC 6.7）：寄存器分配只改值的类型，op 本身不变。`al`/`ax`/`eax`/`rax` 同一单元，
//! 读的位宽由 op 决定（SPEC 6.9 x86 预定）。写 8 / 16 位只改低位：op 把旧值作为 operand 读入，结果即新旧合并；
//! 写 32 位清零高 32 位。`ah`/`ch`/`dh`/`bh` 暂不支持（以后在操作数上另带高字节标记）。

use alloc::boxed::Box;
use alloc::format;
use alloc::vec;

use mlircontext::{Attribute, Extended, Str, Type, TypeTrait};

/// 条件标志 EFLAGS 的单元
pub(super) const EFLAGS_UNIT: u32 = 16;
/// 栈指针 rsp 的编号
pub(super) const RSP: u8 = 4;

/// 条件标志类型名
const EFLAGS: &str = "x86.eflags";

/// 操作的位宽
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum Size {
    /// 8 位
    B,
    /// 16 位
    W,
    /// 32 位
    D,
    /// 64 位
    #[default]
    Q,
}

impl Size {
    /// 位数
    pub const fn bits(self) -> u32 {
        match self {
            Self::B => 8,
            Self::W => 16,
            Self::D => 32,
            Self::Q => 64,
        }
    }

    /// 字节数
    pub const fn bytes(self) -> usize {
        (self.bits() / 8) as usize
    }

    pub(super) const fn from_bits(bits: i64) -> Option<Self> {
        match bits {
            8 => Some(Self::B),
            16 => Some(Self::W),
            32 => Some(Self::D),
            64 => Some(Self::Q),
            _ => None,
        }
    }

    /// 类型名
    const fn type_name(self) -> &'static str {
        match self {
            Self::B => "x86.r8",
            Self::W => "x86.r16",
            Self::D => "x86.r32",
            Self::Q => "x86.r64",
        }
    }

    /// 内存操作数的宽度关键字：`byte ptr` …
    pub(super) const fn ptr(self) -> &'static str {
        match self {
            Self::B => "byte ptr",
            Self::W => "word ptr",
            Self::D => "dword ptr",
            Self::Q => "qword ptr",
        }
    }

    /// 写这么宽是否只改低位（要把旧值读入合并）
    pub(super) const fn partial(self) -> bool {
        matches!(self, Self::B | Self::W)
    }

    /// 把 `v` 截到位宽并按有符号解释
    pub(super) const fn signed(self, v: i64) -> i64 {
        match self {
            Self::B => v as i8 as i64,
            Self::W => v as i16 as i64,
            Self::D => v as i32 as i64,
            Self::Q => v,
        }
    }

    /// 把 `v` 截到位宽并按无符号解释
    pub(super) const fn unsigned(self, v: i64) -> u64 {
        match self {
            Self::B => v as u8 as u64,
            Self::W => v as u16 as u64,
            Self::D => v as u32 as u64,
            Self::Q => v as u64,
        }
    }
}

/// 各位宽的寄存器名，下标即编号
const NAMES: [[&str; 16]; 4] = [
    ["al", "cl", "dl", "bl", "spl", "bpl", "sil", "dil", "r8b", "r9b", "r10b", "r11b", "r12b", "r13b", "r14b", "r15b"],
    ["ax", "cx", "dx", "bx", "sp", "bp", "si", "di", "r8w", "r9w", "r10w", "r11w", "r12w", "r13w", "r14w", "r15w"],
    ["eax", "ecx", "edx", "ebx", "esp", "ebp", "esi", "edi", "r8d", "r9d", "r10d", "r11d", "r12d", "r13d", "r14d", "r15d"],
    ["rax", "rcx", "rdx", "rbx", "rsp", "rbp", "rsi", "rdi", "r8", "r9", "r10", "r11", "r12", "r13", "r14", "r15"],
];

/// 通用寄存器：位宽 + 编号（`None` 为尚未分配的虚拟寄存器）。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Gpr {
    pub size: Size,
    /// 物理编号 0..16；`None`：虚拟寄存器
    pub num: Option<u8>,
}

impl TypeTrait for Gpr {}

impl Gpr {
    /// 物理寄存器
    pub const fn new(size: Size, n: u8) -> Self {
        Self { size, num: Some(n) }
    }

    /// 64 位物理寄存器
    pub const fn q(n: u8) -> Self {
        Self::new(Size::Q, n)
    }

    /// 同一编号、另一位宽
    pub(super) const fn with(self, size: Size) -> Self {
        Self { size, num: self.num }
    }

    /// 读写寄存器时的单元：编号本身（各位宽共用）。虚拟寄存器返回不与物理寄存器冲突的值。
    pub(super) fn unit(&self) -> u32 {
        self.num.map_or(u32::MAX, u32::from)
    }

    /// 汇编名；虚拟寄存器返回 `None`
    pub(super) fn asm_name(&self) -> Option<&'static str> {
        self.num.map(|n| NAMES[self.size as usize][usize::from(n & 15)])
    }

    /// 从汇编名读入（`ah`/`ch`/`dh`/`bh` 不接受）
    pub(super) fn from_asm(s: &str) -> Option<Self> {
        for (i, names) in NAMES.iter().enumerate() {
            if let Some(n) = names.iter().position(|x| *x == s) {
                let size = [Size::B, Size::W, Size::D, Size::Q][i];
                return Some(Self::new(size, n as u8));
            }
        }
        None
    }
}

impl TryFrom<&Type<'_>> for Gpr {
    type Error = ();

    fn try_from(t: &Type<'_>) -> Result<Self, ()> {
        let Type::Extended(e) = t else { return Err(()) };
        let size = [Size::B, Size::W, Size::D, Size::Q].into_iter().find(|s| s.type_name() == &*e.name).ok_or(())?;
        // 编号或在 params 里（API 构造），或按原文在 body 里（IR 文字读入：`<5>`）
        let lit = match (e.params.as_slice(), e.body.as_deref()) {
            ([], None) => None,
            ([Attribute::Int { lit, .. }], None) => Some(&**lit),
            ([], Some(b)) => Some(b.strip_prefix('<').and_then(|b| b.strip_suffix('>')).unwrap_or(b).trim()),
            _ => return Err(()),
        };
        let num = match lit {
            None => None,
            Some(lit) => {
                let n: u8 = lit.parse().map_err(|_| ())?;
                if n > 15 {
                    return Err(());
                }
                Some(n)
            }
        };
        Ok(Self { size, num })
    }
}

impl From<Gpr> for Type<'_> {
    fn from(r: Gpr) -> Self {
        let params = match r.num {
            Some(n) => vec![Attribute::Int {
                lit: Str::from(format!("{n}")),
                ty: None,
            }],
            None => vec![],
        };
        Type::Extended(Box::new(Extended { name: Str::from(r.size.type_name()), body: None, params }))
    }
}

/// 条件标志 EFLAGS
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Eflags;

impl TypeTrait for Eflags {}

impl TryFrom<&Type<'_>> for Eflags {
    type Error = ();

    fn try_from(t: &Type<'_>) -> Result<Self, ()> {
        match t {
            Type::Extended(e) if &*e.name == EFLAGS && e.params.is_empty() && e.body.is_none() => Ok(Self),
            _ => Err(()),
        }
    }
}

impl From<Eflags> for Type<'_> {
    fn from(_: Eflags) -> Self {
        Type::Extended(Box::new(Extended { name: Str::from(EFLAGS), body: None, params: vec![] }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names() {
        assert_eq!(Gpr::from_asm("r8d"), Some(Gpr::new(Size::D, 8)));
        assert_eq!(Gpr::from_asm("sil"), Some(Gpr::new(Size::B, 6)));
        assert_eq!(Gpr::from_asm("ah"), None);
        assert_eq!(Gpr::q(12).with(Size::W).asm_name(), Some("r12w"));
    }

    #[test]
    fn types() {
        let t: Type<'_> = Gpr::new(Size::D, 5).into();
        assert_eq!(format!("{t}"), "!x86.r32<5>");
        assert_eq!(Gpr::try_from(&t), Ok(Gpr::new(Size::D, 5)));
        let f: Type<'_> = Eflags.into();
        assert_eq!(format!("{f}"), "!x86.eflags");
        assert_eq!(Eflags::try_from(&f), Ok(Eflags));
        assert_eq!(Size::D.signed(0xFFFF_FFFF), -1);
        assert_eq!(Size::W.unsigned(-1), 0xFFFF);
    }
}
