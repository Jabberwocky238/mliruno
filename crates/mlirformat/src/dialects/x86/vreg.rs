//! 向量与 AVX-512 / AMX 寄存器类型：`!x86.xmm<n>` / `!x86.ymm<n>` / `!x86.zmm<n>`（n 为 0..32，xmm/ymm/zmm 同一单元），
//! 掩码寄存器 `!x86.k<n>`（0..8），AMX tile 寄存器 `!x86.tmm<n>`（0..8）。不带编号为尚未分配的虚拟寄存器。
//!
//! 向量与 tile 寄存器可带元素类型（`!x86.zmm<1, f32>`、`!x86.tmm<2, bf16>`、只有元素类型的虚拟寄存器 `!x86.ymm<i32>`）：
//! 寄存器分配把 `vector<16xf32>` 换成寄存器时保留元素类型，同一个 op 据此选指令（`vcompressps` / `vpcompressd`、
//! `tdpbf16ps` / `tdpfp16ps`）。通用寄存器作地址时同样可带被指向元素的类型（`!x86.r64<0, bf16>`，见 [`ptr_elem`]）。
//!
//! 上游 x86 向量方言的 op 与机器指令一一对应时是同一个 op（双重身份）：operand 为 `vector<..>` 时是 IR，
//! 寄存器分配把类型换成这里的寄存器类型后即可直接汇编 / 编码。VEX / EVEX 写 xmm/ymm 时清零更高位，
//! 所以三种宽度共用一个寄存器单元。

use alloc::boxed::Box;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Attribute, Extended, FloatKind, Signedness, Str, Type, TypeTrait};

use crate::Reg;

/// 向量寄存器单元的起点（通用寄存器 0..16，EFLAGS 16）
const VEC_UNIT: u32 = 32;
/// 掩码寄存器单元的起点
const K_UNIT: u32 = 64;
/// tile 寄存器单元的起点
const TMM_UNIT: u32 = 72;
/// MMX 寄存器单元的起点
const MM_UNIT: u32 = 80;

/// 寄存器带的元素类型
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Elem {
    Bf16,
    F16,
    F32,
    F64,
    I8,
    I16,
    I32,
    I64,
}

impl Elem {
    const ALL: [Self; 8] = [Self::Bf16, Self::F16, Self::F32, Self::F64, Self::I8, Self::I16, Self::I32, Self::I64];

    const fn name(self) -> &'static str {
        match self {
            Self::Bf16 => "bf16",
            Self::F16 => "f16",
            Self::F32 => "f32",
            Self::F64 => "f64",
            Self::I8 => "i8",
            Self::I16 => "i16",
            Self::I32 => "i32",
            Self::I64 => "i64",
        }
    }

    fn of_name(s: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|e| e.name() == s)
    }

    /// 元素类型；不是这几种为 `None`
    pub fn of_type(t: &Type<'_>) -> Option<Self> {
        Some(match t {
            Type::Float(FloatKind::BF16) => Self::Bf16,
            Type::Float(FloatKind::F16) => Self::F16,
            Type::Float(FloatKind::F32) => Self::F32,
            Type::Float(FloatKind::F64) => Self::F64,
            Type::Integer { signedness: Signedness::Signless, width: 8 } => Self::I8,
            Type::Integer { signedness: Signedness::Signless, width: 16 } => Self::I16,
            Type::Integer { signedness: Signedness::Signless, width: 32 } => Self::I32,
            Type::Integer { signedness: Signedness::Signless, width: 64 } => Self::I64,
            _ => return None,
        })
    }

    pub fn to_type(self) -> Type<'static> {
        let int = |width| Type::Integer { signedness: Signedness::Signless, width };
        match self {
            Self::Bf16 => Type::Float(FloatKind::BF16),
            Self::F16 => Type::Float(FloatKind::F16),
            Self::F32 => Type::Float(FloatKind::F32),
            Self::F64 => Type::Float(FloatKind::F64),
            Self::I8 => int(8),
            Self::I16 => int(16),
            Self::I32 => int(32),
            Self::I64 => int(64),
        }
    }
}

/// 寄存器类型 `!<name>`、`!<name><n>`、`!<name><n, e>`、`!<name><e>` 的编号与元素类型：或在 `params` 里（API 构造），
/// 或按原文在 body 里（IR 文字读入）。不是 `name`、编号不小于 `limit`、写法不对为 `Err`。
pub(super) fn reg_params(t: &Type<'_>, name: &str, limit: u8) -> Result<(Option<u8>, Option<Elem>), ()> {
    let Type::Extended(e) = t else { return Err(()) };
    if &*e.name != name {
        return Err(());
    }
    let (mut num, mut elem) = (None, None);
    let put_num = |num: &mut Option<u8>, elem: &Option<Elem>, n: Option<u8>| -> Result<(), ()> {
        let n = n.ok_or(())?;
        if n >= limit || num.is_some() || elem.is_some() {
            return Err(());
        }
        *num = Some(n);
        Ok(())
    };
    match e.body.as_deref() {
        Some(b) => {
            if !e.params.is_empty() {
                return Err(());
            }
            let b = b.strip_prefix('<').and_then(|b| b.strip_suffix('>')).ok_or(())?;
            for part in b.split(',').map(str::trim) {
                match Elem::of_name(part) {
                    Some(el) if elem.is_none() => elem = Some(el),
                    Some(_) => return Err(()),
                    None => put_num(&mut num, &elem, part.parse().ok())?,
                }
            }
        }
        None => {
            for a in &e.params {
                match a {
                    Attribute::Int { .. } => put_num(&mut num, &elem, a.as_i64().and_then(|v| u8::try_from(v).ok()))?,
                    Attribute::Type(t) if elem.is_none() => elem = Some(Elem::of_type(t).ok_or(())?),
                    _ => return Err(()),
                }
            }
        }
    }
    Ok((num, elem))
}

/// 寄存器类型 `!<name><n, e>`
pub(super) fn reg_type(name: &'static str, num: Option<u8>, elem: Option<Elem>) -> Type<'static> {
    let mut params = Vec::new();
    if let Some(n) = num {
        params.push(Attribute::Int { lit: Str::from(format!("{n}")), ty: None });
    }
    if let Some(e) = elem {
        params.push(Attribute::Type(e.to_type()));
    }
    Type::Extended(Box::new(Extended { name: Str::from(name), body: None, params }))
}

/// 汇编名 `<prefix><n>` 的编号（`n < limit`，不接受前导 0）
fn num_of_asm(s: &str, prefix: &str, limit: u8) -> Option<u8> {
    let d = s.strip_prefix(prefix)?;
    if d.is_empty() || (d.len() > 1 && d.starts_with('0')) || !d.bytes().all(|c| c.is_ascii_digit()) {
        return None;
    }
    let n: u8 = d.parse().ok()?;
    (n < limit).then_some(n)
}

/// `t` 是不是本文件的寄存器类型（向量、掩码、tile）：双重身份的 op 据此判断是否已分配寄存器
pub(super) fn is_reg(t: &Type<'_>) -> bool {
    Vreg::from_type(t).is_ok() || Kreg::from_type(t).is_ok() || Tmm::from_type(t).is_ok() || Mmx::from_type(t).is_ok()
}

/// 作地址的通用寄存器所带的被指向元素类型（`!x86.r64<0, bf16>` → bf16）
pub(super) fn ptr_elem(t: &Type<'_>) -> Option<Elem> {
    reg_params(t, "x86.r64", 16).ok().and_then(|(_, e)| e)
}

/// 向量寄存器的宽度
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum VecWidth {
    /// 128 位 xmm
    #[default]
    X,
    /// 256 位 ymm
    Y,
    /// 512 位 zmm
    Z,
}

impl VecWidth {
    /// 位数
    pub const fn bits(self) -> u32 {
        128 << self as u32
    }

    pub(super) const fn prefix(self) -> &'static str {
        match self {
            Self::X => "xmm",
            Self::Y => "ymm",
            Self::Z => "zmm",
        }
    }

    const fn type_name(self) -> &'static str {
        match self {
            Self::X => "x86.xmm",
            Self::Y => "x86.ymm",
            Self::Z => "x86.zmm",
        }
    }

    const ALL: [Self; 3] = [Self::X, Self::Y, Self::Z];
}

/// 向量寄存器：宽度、编号（`None` 为虚拟寄存器）、元素类型
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Vreg {
    pub width: VecWidth,
    /// 物理编号 0..32；`None`：虚拟寄存器
    pub num: Option<u8>,
    pub elem: Option<Elem>,
}

impl TypeTrait for Vreg {}

impl Vreg {
    /// 物理寄存器
    pub const fn new(width: VecWidth, n: u8) -> Self {
        Self { width, num: Some(n), elem: None }
    }

    /// 带元素类型
    pub const fn of(self, elem: Option<Elem>) -> Self {
        Self { elem, ..self }
    }

    /// 宽度为 `width` 的任一向量寄存器类型
    pub(super) fn of_width(t: &Type<'_>, width: VecWidth) -> Option<Self> {
        Self::from_type(t).ok().filter(|r| r.width == width)
    }
}

impl Reg for Vreg {
    fn from_type(t: &Type<'_>) -> Result<Self, ()> {
        for width in VecWidth::ALL {
            if let Ok((num, elem)) = reg_params(t, width.type_name(), 32) {
                return Ok(Self { width, num, elem });
            }
        }
        Err(())
    }

    fn to_type(self) -> Type<'static> {
        reg_type(self.width.type_name(), self.num, self.elem)
    }

    fn asm_name(&self) -> Option<String> {
        self.num.map(|n| format!("{}{n}", self.width.prefix()))
    }

    fn from_asm(s: &str) -> Option<Self> {
        VecWidth::ALL.into_iter().find_map(|w| num_of_asm(s, w.prefix(), 32).map(|n| Self::new(w, n)))
    }

    fn num(&self) -> Option<u32> {
        self.num.map(u32::from)
    }

    fn with_num(self, n: u32) -> Option<Self> {
        (n < 32).then_some(Self { num: Some(n as u8), ..self })
    }

    fn unit(&self) -> u32 {
        self.num.map_or(u32::MAX, |n| VEC_UNIT + u32::from(n))
    }

    fn def_unit(&self) -> Option<u32> {
        Some(self.unit())
    }
}

/// 掩码寄存器 k0..k7
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Kreg {
    pub num: Option<u8>,
}

impl TypeTrait for Kreg {}

impl Reg for Kreg {
    fn from_type(t: &Type<'_>) -> Result<Self, ()> {
        match reg_params(t, "x86.k", 8)? {
            (num, None) => Ok(Self { num }),
            _ => Err(()),
        }
    }

    fn to_type(self) -> Type<'static> {
        reg_type("x86.k", self.num, None)
    }

    fn asm_name(&self) -> Option<String> {
        self.num.map(|n| format!("k{n}"))
    }

    fn from_asm(s: &str) -> Option<Self> {
        num_of_asm(s, "k", 8).map(|n| Self { num: Some(n) })
    }

    fn num(&self) -> Option<u32> {
        self.num.map(u32::from)
    }

    fn with_num(self, n: u32) -> Option<Self> {
        (n < 8).then_some(Self { num: Some(n as u8) })
    }

    fn unit(&self) -> u32 {
        self.num.map_or(u32::MAX, |n| K_UNIT + u32::from(n))
    }

    fn def_unit(&self) -> Option<u32> {
        Some(self.unit())
    }
}

/// MMX 寄存器 mm0..mm7（`!x86.mm<n>`）
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Mmx {
    pub num: Option<u8>,
}

impl TypeTrait for Mmx {}

impl Reg for Mmx {
    fn from_type(t: &Type<'_>) -> Result<Self, ()> {
        match reg_params(t, "x86.mm", 8)? {
            (num, None) => Ok(Self { num }),
            _ => Err(()),
        }
    }

    fn to_type(self) -> Type<'static> {
        reg_type("x86.mm", self.num, None)
    }

    fn asm_name(&self) -> Option<String> {
        self.num.map(|n| format!("mm{n}"))
    }

    fn from_asm(s: &str) -> Option<Self> {
        num_of_asm(s, "mm", 8).map(|n| Self { num: Some(n) })
    }

    fn num(&self) -> Option<u32> {
        self.num.map(u32::from)
    }

    fn with_num(self, n: u32) -> Option<Self> {
        (n < 8).then_some(Self { num: Some(n as u8) })
    }

    fn unit(&self) -> u32 {
        self.num.map_or(u32::MAX, |n| MM_UNIT + u32::from(n))
    }

    fn def_unit(&self) -> Option<u32> {
        Some(self.unit())
    }
}

/// AMX tile 寄存器 tmm0..tmm7，可带元素类型
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Tmm {
    pub num: Option<u8>,
    pub elem: Option<Elem>,
}

impl TypeTrait for Tmm {}

impl Tmm {
    /// 物理寄存器 `n`，元素类型 `elem`
    pub const fn new(n: u8, elem: Option<Elem>) -> Self {
        Self { num: Some(n), elem }
    }
}

impl Reg for Tmm {
    fn from_type(t: &Type<'_>) -> Result<Self, ()> {
        reg_params(t, "x86.tmm", 8).map(|(num, elem)| Self { num, elem })
    }

    fn to_type(self) -> Type<'static> {
        reg_type("x86.tmm", self.num, self.elem)
    }

    fn asm_name(&self) -> Option<String> {
        self.num.map(|n| format!("tmm{n}"))
    }

    fn from_asm(s: &str) -> Option<Self> {
        num_of_asm(s, "tmm", 8).map(|n| Self::new(n, None))
    }

    fn num(&self) -> Option<u32> {
        self.num.map(u32::from)
    }

    fn with_num(self, n: u32) -> Option<Self> {
        (n < 8).then_some(Self { num: Some(n as u8), elem: self.elem })
    }

    fn unit(&self) -> u32 {
        self.num.map_or(u32::MAX, |n| TMM_UNIT + u32::from(n))
    }

    fn def_unit(&self) -> Option<u32> {
        Some(self.unit())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names() {
        assert_eq!(Vreg::from_asm("ymm13"), Some(Vreg::new(VecWidth::Y, 13)));
        assert_eq!(Vreg::from_asm("zmm31"), Some(Vreg::new(VecWidth::Z, 31)));
        assert_eq!(Vreg::from_asm("xmm32"), None);
        assert_eq!(Vreg::from_asm("xmm01"), None);
        assert_eq!(Kreg::from_asm("k7").and_then(|k| k.num), Some(7));
        assert_eq!(Kreg::from_asm("k8"), None);
        assert_eq!(Tmm::from_asm("tmm3").and_then(|t| t.asm_name()), Some(String::from("tmm3")));
        assert_eq!(Vreg::new(VecWidth::X, 5).unit(), Vreg::new(VecWidth::Z, 5).unit());
    }

    #[test]
    fn types() {
        let t = Vreg::new(VecWidth::Y, 3).to_type();
        assert_eq!(format!("{t}"), "!x86.ymm<3>");
        assert_eq!(Vreg::from_type(&t), Ok(Vreg::new(VecWidth::Y, 3)));
        assert_eq!(Vreg::from_type(&Vreg::default().to_type()), Ok(Vreg::default()));
        let z = Vreg::new(VecWidth::Z, 1).of(Some(Elem::F32)).to_type();
        assert_eq!(format!("{z}"), "!x86.zmm<1, f32>");
        assert_eq!(Vreg::from_type(&z), Ok(Vreg::new(VecWidth::Z, 1).of(Some(Elem::F32))));
        assert_eq!(format!("{}", Tmm::new(2, None).to_type()), "!x86.tmm<2>");
        let tb = Tmm::new(1, Some(Elem::Bf16)).to_type();
        assert_eq!(format!("{tb}"), "!x86.tmm<1, bf16>");
        assert_eq!(Tmm::from_type(&tb), Ok(Tmm::new(1, Some(Elem::Bf16))));
        assert_eq!(format!("{}", Tmm { num: None, elem: Some(Elem::I8) }.to_type()), "!x86.tmm<i8>");
        assert_eq!(format!("{}", Kreg { num: None }.to_type()), "!x86.k");
        assert!(Kreg::from_type(&t).is_err());
        assert_eq!(ptr_elem(&reg_type("x86.r64", Some(0), Some(Elem::Bf16))), Some(Elem::Bf16));
    }
}
