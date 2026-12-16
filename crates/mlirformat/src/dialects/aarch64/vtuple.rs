//! 连号向量寄存器组（元组）：`ld2` / `ld3` / `ld4`、`st2..4`、多寄存器的 `ld1` / `st1`、`tbl` / `tbx` 多表的寄存器列表。
//!
//! 类型 `!aarch64.v<N>x<排列>`（可带首寄存器号，如 `!aarch64.v2x16b<3>` 为 `{v3.16b, v4.16b}`）：N 个寄存器、同一个排列，
//! 编号依次加 1，模 32 绕回（`{v31.16b, v0.16b}` 合法）；没有对齐要求（AdvSIMD 的多寄存器列表只要连号）。
//! 寄存器单元按首寄存器记（同 [`super::VReg`]）；元组占的其余单元由寄存器分配按 N 展开。

use alloc::boxed::Box;
use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use mlircontext::{Attribute, Extended, Str, Type, TypeTrait};

use super::reg::FP_UNIT;
use super::vreg::{arrangement, parse_arrangement, VSize};
use crate::Reg;

/// N 个连号向量寄存器（N = 2 / 3 / 4）：Q 位、元素宽度、首寄存器编号（`None` 为虚拟寄存器）
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct VRegN<const N: u8> {
    pub q: bool,
    pub size: VSize,
    pub num: Option<u8>,
}

/// 两个连号向量寄存器
pub type VReg2 = VRegN<2>;
/// 三个连号向量寄存器
pub type VReg3 = VRegN<3>;
/// 四个连号向量寄存器
pub type VReg4 = VRegN<4>;

impl<const N: u8> TypeTrait for VRegN<N> {}

impl<const N: u8> VRegN<N> {
    /// 128 位、元素 `size` 的虚拟元组
    pub const fn q(size: VSize) -> Self {
        Self { q: true, size, num: None }
    }

    /// 类型名前缀 `aarch64.v<N>x`
    fn prefix() -> String {
        format!("aarch64.v{N}x")
    }

    /// 类型名去掉 [`Self::prefix`]（`aarch64.v{N}x`）后的余下部分；不拼字符串（`from_type` 在寄存器分配等处每个类型都要问，
    /// VRegList 一次问三种：统筹采样 regex_lite release 里这两处 format! 约 1%）。N 是一位数
    fn strip_prefix(name: &str) -> Option<&str> {
        let rest = name.strip_prefix("aarch64.v")?;
        let (&d, rest) = rest.as_bytes().split_first()?;
        (N < 10 && d == b'0' + N).then_some(())?;
        rest.strip_prefix(b"x").map(|r| &name[name.len() - r.len()..])
    }
}

impl<const N: u8> Reg for VRegN<N> {
    fn from_type(t: &Type<'_>) -> Result<Self, ()> {
        let Type::Extended(e) = t else { return Err(()) };
        let (q, size) = Self::strip_prefix(&e.name).and_then(parse_arrangement).ok_or(())?;
        let num = match e.params.first() {
            None => None,
            Some(a @ Attribute::Int { .. }) => Some(a.as_i64().and_then(|v| u8::try_from(v).ok()).filter(|&n| n <= 31).ok_or(())?),
            Some(_) => return Err(()),
        };
        Ok(Self { q, size, num })
    }

    fn to_type(self) -> Type<'static> {
        let params = match self.num {
            Some(n) => vec![Attribute::bare_int(i64::from(n))],
            None => vec![],
        };
        Type::Extended(Box::new(Extended { name: Str::from(format!("{}{}", Self::prefix(), arrangement(self.q, self.size))), body: None, params }))
    }

    fn asm_name(&self) -> Option<String> {
        let n = self.num?;
        let arr = arrangement(self.q, self.size);
        let regs: Vec<String> = (0..N).map(|i| format!("v{}.{arr}", (n + i) % 32)).collect();
        Some(format!("{{{}}}", regs.join(", ")))
    }

    /// `{v3.16b, v4.16b}`（逗号后空格可有可无，也认 llvm-mc 的 `{ v3.16b, v4.16b }`）
    fn from_asm(s: &str) -> Option<Self> {
        let inner = s.trim().strip_prefix('{')?.strip_suffix('}')?;
        let regs: Vec<&str> = inner.split(',').map(str::trim).collect();
        if regs.len() != usize::from(N) {
            return None;
        }
        let mut first: Option<(u8, bool, VSize)> = None;
        for (i, r) in regs.iter().enumerate() {
            let (n, arr) = r.strip_prefix('v')?.split_once('.')?;
            let n: u8 = n.parse().ok().filter(|&n| n <= 31)?;
            let (q, size) = parse_arrangement(arr)?;
            match first {
                None => first = Some((n, q, size)),
                Some((n0, q0, s0)) => {
                    if (n0 + i as u8) % 32 != n || q0 != q || s0 != size {
                        return None;
                    }
                }
            }
        }
        let (n, q, size) = first?;
        Some(Self { q, size, num: Some(n) })
    }

    fn num(&self) -> Option<u32> {
        self.num.map(u32::from)
    }

    fn with_num(self, n: u32) -> Option<Self> {
        (n <= 31).then_some(Self { num: Some(n as u8), ..self })
    }

    fn unit(&self) -> u32 {
        self.num.map_or(u32::MAX, |n| FP_UNIT + u32::from(n))
    }

    fn def_unit(&self) -> Option<u32> {
        Some(self.unit())
    }
}

/// N 个连号的查表寄存器（`tbl` / `tbx` 的表，排列固定 `16b`）：值的类型同 [`VRegN`]（`!aarch64.v<N>x16b`），
/// 读写宽度固定，机器码读回时排列不取缺省
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct VTableN<const N: u8> {
    /// 首寄存器编号；`None`：虚拟寄存器
    pub num: Option<u8>,
}

/// 两个连号的查表寄存器
pub type VTable2 = VTableN<2>;

impl<const N: u8> VTableN<N> {
    const fn regs(self) -> VRegN<N> {
        VRegN { q: true, size: VSize::B, num: self.num }
    }
}

impl<const N: u8> Reg for VTableN<N> {
    fn from_type(t: &Type<'_>) -> Result<Self, ()> {
        VRegN::<N>::from_type(t).map(|r| Self { num: r.num })
    }

    fn to_type(self) -> Type<'static> {
        self.regs().to_type()
    }

    fn asm_name(&self) -> Option<String> {
        self.regs().asm_name()
    }

    fn from_asm(s: &str) -> Option<Self> {
        VRegN::<N>::from_asm(s).filter(|r| r.q && r.size == VSize::B).map(|r| Self { num: r.num })
    }

    fn num(&self) -> Option<u32> {
        self.num.map(u32::from)
    }

    fn with_num(self, n: u32) -> Option<Self> {
        (n <= 31).then_some(Self { num: Some(n as u8) })
    }

    fn unit(&self) -> u32 {
        self.regs().unit()
    }

    fn def_unit(&self) -> Option<u32> {
        self.regs().def_unit()
    }
}

/// 个数在运行时的元组（2..=4 个）：只给伪 op `aarch64.vtuple` / `aarch64.vtuple_get` 用（一个 op 要接各种个数）；
/// 具体指令的操作数用定长的 [`VReg2`] / [`VReg3`] / [`VReg4`]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct VRegList {
    /// 寄存器个数
    pub n: u8,
    pub q: bool,
    pub size: VSize,
    pub num: Option<u8>,
}

impl TypeTrait for VRegList {}

impl VRegList {
    fn fixed(self) -> (u8, VRegN<2>) {
        (self.n, VRegN { q: self.q, size: self.size, num: self.num })
    }
}

impl Reg for VRegList {
    fn from_type(t: &Type<'_>) -> Result<Self, ()> {
        let r2 = VReg2::from_type(t).map(|r| (2, r.q, r.size, r.num));
        let r3 = VReg3::from_type(t).map(|r| (3, r.q, r.size, r.num));
        let r4 = VReg4::from_type(t).map(|r| (4, r.q, r.size, r.num));
        let (n, q, size, num) = r2.or(r3).or(r4)?;
        Ok(Self { n, q, size, num })
    }

    fn to_type(self) -> Type<'static> {
        let (n, r) = self.fixed();
        match n {
            3 => VReg3 { q: r.q, size: r.size, num: r.num }.to_type(),
            4 => VReg4 { q: r.q, size: r.size, num: r.num }.to_type(),
            _ => r.to_type(),
        }
    }

    fn asm_name(&self) -> Option<String> {
        let (n, r) = self.fixed();
        match n {
            3 => VReg3 { q: r.q, size: r.size, num: r.num }.asm_name(),
            4 => VReg4 { q: r.q, size: r.size, num: r.num }.asm_name(),
            _ => r.asm_name(),
        }
    }

    fn from_asm(s: &str) -> Option<Self> {
        let r2 = VReg2::from_asm(s).map(|r| (2, r.q, r.size, r.num));
        let r3 = VReg3::from_asm(s).map(|r| (3, r.q, r.size, r.num));
        let r4 = VReg4::from_asm(s).map(|r| (4, r.q, r.size, r.num));
        let (n, q, size, num) = r2.or(r3).or(r4)?;
        Some(Self { n, q, size, num })
    }

    fn num(&self) -> Option<u32> {
        self.num.map(u32::from)
    }

    fn with_num(self, n: u32) -> Option<Self> {
        (n <= 31).then_some(Self { num: Some(n as u8), ..self })
    }

    fn unit(&self) -> u32 {
        self.num.map_or(u32::MAX, |n| FP_UNIT + u32::from(n))
    }

    fn def_unit(&self) -> Option<u32> {
        Some(self.unit())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn asm_round_trip_and_wrap() {
        let t = VReg2 { q: true, size: VSize::B, num: Some(31) };
        assert_eq!(t.asm_name().as_deref(), Some("{v31.16b, v0.16b}"));
        assert_eq!(VReg2::from_asm("{v31.16b, v0.16b}"), Some(t));
        assert_eq!(VReg3::from_asm("{ v1.4s, v2.4s, v3.4s }"), Some(VReg3 { q: true, size: VSize::S, num: Some(1) }));
        // 不连号 / 排列不一致 / 个数不对
        assert_eq!(VReg2::from_asm("{v1.16b, v3.16b}"), None);
        assert_eq!(VReg2::from_asm("{v1.16b, v2.8b}"), None);
        assert_eq!(VReg2::from_asm("{v1.16b, v2.16b, v3.16b}"), None);
        // 类型往返
        let ty = VReg4 { q: false, size: VSize::H, num: Some(5) }.to_type();
        assert_eq!(VReg4::from_type(&ty), Ok(VReg4 { q: false, size: VSize::H, num: Some(5) }));
        assert!(VReg2::from_type(&ty).is_err());
    }

    /// 不拼字符串的前缀匹配：N 对、紧跟 x 才认，余下部分原样交给排列解析
    #[test]
    fn strip_prefix_without_format() {
        assert_eq!(VReg2::strip_prefix("aarch64.v2x16b"), Some("16b"));
        assert_eq!(VReg3::strip_prefix("aarch64.v3x4s"), Some("4s"));
        assert_eq!(VReg2::strip_prefix("aarch64.v3x16b"), None);
        assert_eq!(VReg2::strip_prefix("aarch64.v2y16b"), None);
        assert_eq!(VReg2::strip_prefix("aarch64.w2x16b"), None);
        assert_eq!(VReg2::strip_prefix("aarch64.v"), None);
    }
}
