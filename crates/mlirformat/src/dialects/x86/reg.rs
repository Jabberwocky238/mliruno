//! 寄存器类型：通用寄存器 `!x86.r8` / `!x86.r16` / `!x86.r32` / `!x86.r64`（虚拟），`!x86.r64<3>`（物理，即 rbx）；
//! 条件标志 `!x86.eflags`。
//!
//! 寄存器放在值的类型上（SPEC 6.7）：寄存器分配只改值的类型，op 本身不变。`al`/`ax`/`eax`/`rax` 同一单元，
//! 读的位宽由 op 决定（SPEC 6.9 x86 预定）。写 8 / 16 位只改低位：op 把旧值作为 operand 读入，结果即新旧合并；
//! 写 32 位清零高 32 位。`ah`/`ch`/`dh`/`bh` 暂不支持（以后在操作数上另带高字节标记）。

use alloc::boxed::Box;
use alloc::format;
use alloc::vec;

use alloc::string::String;

use mlircontext::{Attribute, Extended, Str, Type, TypeTrait};

use crate::{Cursor, ParseError, PropValue, Reg};
use mlircontext::Slot;

/// 条件标志 EFLAGS 的单元
pub(super) const EFLAGS_UNIT: u32 = 88;
/// x87 状态（寄存器栈、控制字、状态字）的单元
pub(super) const X87_UNIT: u32 = 89;
/// 栈指针 rsp 的编号
pub(super) const RSP: u8 = 4;

/// 条件标志类型名
const EFLAGS: &str = "x86.eflags";
const X87_STATE: &str = "x86.x87";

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

/// 各位宽的寄存器名，下标即编号（16..32 为 APX 的扩展寄存器 r16..r31）
const NAMES: [[&str; 32]; 4] = [
    [
        "al", "cl", "dl", "bl", "spl", "bpl", "sil", "dil", "r8b", "r9b", "r10b", "r11b", "r12b", "r13b", "r14b", "r15b", "r16b", "r17b", "r18b", "r19b", "r20b", "r21b", "r22b", "r23b", "r24b", "r25b", "r26b", "r27b", "r28b", "r29b", "r30b", "r31b",
    ],
    [
        "ax", "cx", "dx", "bx", "sp", "bp", "si", "di", "r8w", "r9w", "r10w", "r11w", "r12w", "r13w", "r14w", "r15w", "r16w", "r17w", "r18w", "r19w", "r20w", "r21w", "r22w", "r23w", "r24w", "r25w", "r26w", "r27w", "r28w", "r29w", "r30w", "r31w",
    ],
    [
        "eax", "ecx", "edx", "ebx", "esp", "ebp", "esi", "edi", "r8d", "r9d", "r10d", "r11d", "r12d", "r13d", "r14d", "r15d", "r16d", "r17d", "r18d", "r19d", "r20d", "r21d", "r22d", "r23d", "r24d", "r25d", "r26d", "r27d", "r28d", "r29d", "r30d", "r31d",
    ],
    [
        "rax", "rcx", "rdx", "rbx", "rsp", "rbp", "rsi", "rdi", "r8", "r9", "r10", "r11", "r12", "r13", "r14", "r15", "r16", "r17", "r18", "r19", "r20", "r21", "r22", "r23", "r24", "r25", "r26", "r27", "r28", "r29", "r30", "r31",
    ],
];

/// 通用寄存器：位宽 + 编号（`None` 为尚未分配的虚拟寄存器）。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Gpr {
    pub size: Size,
    /// 物理编号 0..32（16..32 要 APX）；`None`：虚拟寄存器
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
        self.num.map(|n| NAMES[self.size as usize][usize::from(n & 31)])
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

    /// `!x86.r64`、`!x86.r64<3>`；作地址时可带被指向元素的类型（`!x86.r64<3, bf16>`，见 `vreg::ptr_elem`），这里不管它
    fn try_from(t: &Type<'_>) -> Result<Self, ()> {
        let Type::Extended(e) = t else { return Err(()) };
        let size = [Size::B, Size::W, Size::D, Size::Q].into_iter().find(|s| s.type_name() == &*e.name).ok_or(())?;
        let (num, _) = super::vreg::reg_params(t, size.type_name(), 32)?;
        Ok(Self { size, num })
    }
}

impl From<Gpr> for Type<'_> {
    fn from(r: Gpr) -> Self {
        let params = match r.num {
            Some(n) => vec![Attribute::bare_int(i64::from(n))],
            None => vec![],
        };
        Type::Extended(Box::new(Extended { name: Str::from(r.size.type_name()), body: None, params }))
    }
}

impl Reg for Gpr {
    fn from_type(t: &Type<'_>) -> Result<Self, ()> {
        Self::try_from(t)
    }

    fn to_type(self) -> Type<'static> {
        self.into()
    }

    fn asm_name(&self) -> Option<String> {
        Gpr::asm_name(self).map(String::from)
    }

    fn from_asm(s: &str) -> Option<Self> {
        Gpr::from_asm(s)
    }

    fn num(&self) -> Option<u32> {
        self.num.map(u32::from)
    }

    fn with_num(self, n: u32) -> Option<Self> {
        u8::try_from(n).ok().filter(|n| *n < 32).map(|n| Self::new(self.size, n))
    }

    fn unit(&self) -> u32 {
        Gpr::unit(self)
    }

    fn def_unit(&self) -> Option<u32> {
        Some(Gpr::unit(self))
    }
}

/// 操作位宽作属性（没有结果寄存器的 op，如 `cmp`、写内存）：通用格式里是位数 `size = 64`
impl PropValue for Size {
    fn from_attr(itn: &mlircontext::Interners, a: Option<&Attribute<'_>>, spec: &Slot) -> Result<Self, ()> {
        Self::from_bits(<i64 as PropValue>::from_attr(itn, a, spec)?).ok_or(())
    }

    fn to_attr(&self, itn: &mlircontext::Interners, spec: &Slot) -> Option<Attribute<'static>> {
        i64::from(self.bits()).to_attr(itn, spec)
    }

    fn parse(p: &mut Cursor<'_, '_>, spec: &Slot) -> Result<Self, ParseError> {
        let v = <i64 as PropValue>::parse(p, spec)?;
        Self::from_bits(v).map_or_else(|| p.err(format!("位宽 {v} 应为 8 / 16 / 32 / 64")), Ok)
    }

    fn print(&self, _: &mlircontext::Interners, _: &Slot) -> String {
        format!("{}", self.bits())
    }

    fn present(&self, _: &mlircontext::Interners, _: &Slot) -> bool {
        true
    }

    fn absent(_: &mlircontext::Interners, _: &Slot) -> Self {
        Self::Q
    }

    fn ahead(p: &mut Cursor<'_, '_>, spec: &Slot) -> bool {
        <i64 as PropValue>::ahead(p, spec)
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

impl Reg for Eflags {
    fn from_type(t: &Type<'_>) -> Result<Self, ()> {
        Self::try_from(t)
    }

    fn to_type(self) -> Type<'static> {
        self.into()
    }

    fn asm_name(&self) -> Option<String> {
        None
    }

    fn from_asm(_: &str) -> Option<Self> {
        None
    }

    fn num(&self) -> Option<u32> {
        None
    }

    fn with_num(self, _: u32) -> Option<Self> {
        None
    }

    fn unit(&self) -> u32 {
        EFLAGS_UNIT
    }

    fn def_unit(&self) -> Option<u32> {
        Some(EFLAGS_UNIT)
    }
}

/// x87 的全部状态（寄存器栈 st(0)..st(7)、控制字、状态字）：x87 指令都读写它，`st(i)` 是栈里的下标（op 的属性）
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct X87;

impl TypeTrait for X87 {}

impl Reg for X87 {
    fn from_type(t: &Type<'_>) -> Result<Self, ()> {
        match t {
            Type::Extended(e) if &*e.name == X87_STATE && e.params.is_empty() && e.body.is_none() => Ok(Self),
            _ => Err(()),
        }
    }

    fn to_type(self) -> Type<'static> {
        Type::Extended(Box::new(Extended { name: Str::from(X87_STATE), body: None, params: vec![] }))
    }

    fn asm_name(&self) -> Option<String> {
        None
    }

    fn from_asm(_: &str) -> Option<Self> {
        None
    }

    fn num(&self) -> Option<u32> {
        None
    }

    fn with_num(self, _: u32) -> Option<Self> {
        None
    }

    fn unit(&self) -> u32 {
        X87_UNIT
    }

    fn def_unit(&self) -> Option<u32> {
        Some(X87_UNIT)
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
