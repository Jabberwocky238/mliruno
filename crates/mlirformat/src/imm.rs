//! 机器 op 的立即数字段（SPEC 6.8.1）：各种 Rust 整数，以及限定范围的 [`ImmIn`]、[`UImm`]、[`RShift`]、[`PairOff`]。
//!
//! 都实现汇编（[`AsmValue`]）、机器码（[`McBits`]）、IR（[`PropValue`]）三种读写。限定范围的给出 `new`（不在范围里为 `None`）与
//! `bad`（报错的话），读入时都查范围，读写共用 [`ranged`]。

use alloc::format;
use alloc::string::String;

use mlircontext::{Attr, AttrData, Interners, Slot, Ty};

use crate::{ApInt, AsmCursor, AsmValue, Cursor, McBits, ParseError, PrintError, PropValue};

macro_rules! int_value {
    ($($t:ty => $signed:expr),*) => {$(
        impl AsmValue for $t {
            fn asm_print(&self) -> Result<String, PrintError> {
                Ok(format!("{self}"))
            }

            fn asm_parse(p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
                let v = p.int()?;
                <$t>::try_from(v).or_else(|_| p.err(format!("{v} 超出 {} 的范围", stringify!($t))))
            }
        }

        impl McBits for $t {
            const SIGNED: bool = $signed;

            fn to_bits(&self) -> Option<i64> {
                Some(*self as i64)
            }

            fn from_bits(v: i64) -> Option<Self> {
                Some(v as $t)
            }
        }

        impl PropValue for $t {
            fn from_attr(itn: &Interners, a: Option<Attr>, _: &Slot) -> Result<Self, ()> {
                let Some(a) = a else { return Ok(0) };
                if !matches!(itn.attr_data(a), AttrData::Int { .. } | AttrData::WideInt { .. }) {
                    return Err(());
                }
                // 按自带类型（不带类型时按 i64）读，再按本类型的符号取值
                let i = ApInt::own(itn, a).or_else(|| ApInt::of_attr(itn, a, Ty::I64)).ok_or(())?;
                <$t>::try_from(if $signed { i.signed() } else { i.unsigned() as i128 }).map_err(|_| ())
            }

            fn to_attr(&self, itn: &Interners, spec: &Slot) -> Option<Attr> {
                // 带上类型（缺省 i64，同读入不带类型的数）：打印后再读回来是同一个属性
                Some(itn.attr(AttrData::int(*self as i128, Some(spec.int_type(itn).unwrap_or(Ty::I64)))))
            }

            fn parse(p: &mut Cursor<'_, '_>, _: &Slot) -> Result<Self, ParseError> {
                let neg = p.eat("-");
                let v: i128 = p.number()?;
                let v = if neg { -v } else { v };
                <$t>::try_from(v).or_else(|_| p.err(format!("{v} 超出 {} 的范围", stringify!($t))))
            }

            fn print(&self, _: &Interners, _: &Slot) -> String {
                format!("{self}")
            }

            fn present(&self, _: &Interners, _: &Slot) -> bool {
                *self != 0
            }

            fn absent(_: &Interners, _: &Slot) -> Self {
                0
            }

            fn ahead(p: &mut Cursor<'_, '_>, _: &Slot) -> bool {
                p.ws();
                p.peek().is_some_and(|c| c.is_ascii_digit() || c == b'-')
            }
        }
    )*};
}

int_value!(u8 => false, u16 => false, u32 => false, u64 => false, i8 => true, i16 => true, i32 => true, i64 => true);

/// `ranged!([常量参数] 类型, 里面的整数类型, 可选组缺席时的值)`：汇编与 IR 的读写，读入时经 `new` 查范围
macro_rules! ranged {
    ([$($g:tt)*] $t:ty, $int:ty, $absent:literal) => {
        impl<$($g)*> AsmValue for $t {
            fn asm_print(&self) -> Result<String, PrintError> {
                self.0.asm_print()
            }

            fn asm_parse(p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
                let v = p.int()?;
                i64::try_from(v).ok().and_then(Self::new).map_or_else(|| p.err(Self::bad(v)), Ok)
            }
        }

        impl<$($g)*> PropValue for $t {
            fn from_attr(itn: &Interners, a: Option<Attr>, spec: &Slot) -> Result<Self, ()> {
                Self::new(<$int as PropValue>::from_attr(itn, a, spec)?.into()).ok_or(())
            }

            fn to_attr(&self, itn: &Interners, spec: &Slot) -> Option<Attr> {
                self.0.to_attr(itn, spec)
            }

            fn parse(p: &mut Cursor<'_, '_>, spec: &Slot) -> Result<Self, ParseError> {
                let v = <$int as PropValue>::parse(p, spec)?;
                Self::new(v.into()).map_or_else(|| p.err(Self::bad(v.into())), Ok)
            }

            fn print(&self, itn: &Interners, spec: &Slot) -> String {
                self.0.print(itn, spec)
            }

            fn present(&self, itn: &Interners, spec: &Slot) -> bool {
                self.0.present(itn, spec)
            }

            fn absent(_: &Interners, _: &Slot) -> Self {
                Self($absent)
            }

            fn ahead(p: &mut Cursor<'_, '_>, spec: &Slot) -> bool {
                <$int as PropValue>::ahead(p, spec)
            }
        }
    };
}

/// `LO..=HI` 里 `STEP` 的倍数；`NZ`：不能为 0（为 0 的编码是保留或提示）
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ImmIn<const LO: i64, const HI: i64, const STEP: i64 = 1, const NZ: bool = false>(pub i64);

ranged!([const LO: i64, const HI: i64, const STEP: i64, const NZ: bool] ImmIn<LO, HI, STEP, NZ>, i64, 0);

impl<const LO: i64, const HI: i64, const STEP: i64, const NZ: bool> ImmIn<LO, HI, STEP, NZ> {
    /// 不在范围里则 `None`
    pub fn new(v: i64) -> Option<Self> {
        ((LO..=HI).contains(&v) && v % STEP == 0 && !(NZ && v == 0)).then_some(Self(v))
    }

    fn bad(v: i128) -> String {
        format!("{v} 不是 {LO}..={HI} 里 {STEP} 的{}倍数", if NZ { "非零" } else { "" })
    }
}

impl<const LO: i64, const HI: i64, const STEP: i64, const NZ: bool> McBits for ImmIn<LO, HI, STEP, NZ> {
    const SIGNED: bool = LO < 0;

    fn to_bits(&self) -> Option<i64> {
        Self::new(self.0).map(|v| v.0)
    }

    fn from_bits(v: i64) -> Option<Self> {
        Self::new(v)
    }
}

/// `N` 位无符号立即数
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct UImm<const N: u32>(pub u32);

ranged!([const N: u32] UImm<N>, u32, 0);

impl<const N: u32> UImm<N> {
    fn new(v: i64) -> Option<Self> {
        (0..1i64 << N).contains(&v).then_some(Self(v as u32))
    }

    fn bad(v: i128) -> String {
        format!("{v} 超出 {N} 位无符号数的范围")
    }
}

impl<const N: u32> McBits for UImm<N> {
    const SIGNED: bool = false;

    fn to_bits(&self) -> Option<i64> {
        Some(i64::from(self.0))
    }

    fn from_bits(v: i64) -> Option<Self> {
        Some(Self(v as u32))
    }
}

/// 右移的移位量 `1..=L`（`L` 为道宽）：编码成 `L - n`（NEON 移位立即数 `immh:immb = 2L - n` 的低位，高位是道宽的前缀，在 op 上）
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RShift<const L: u32>(pub u32);

ranged!([const L: u32] RShift<L>, u32, 1);

impl<const L: u32> RShift<L> {
    fn new(v: i64) -> Option<Self> {
        (1..=i64::from(L)).contains(&v).then_some(Self(v as u32))
    }

    fn bad(v: i128) -> String {
        format!("{v} 不在 1..={L} 里")
    }
}

impl<const L: u32> McBits for RShift<L> {
    const SIGNED: bool = false;

    fn to_bits(&self) -> Option<i64> {
        Self::new(self.0.into()).map(|n| i64::from(L - n.0))
    }

    fn from_bits(v: i64) -> Option<Self> {
        Self::new(i64::from(L) - v)
    }
}

/// 成对存取的字节偏移：编码成按 `S` 字节缩放的 7 位有符号数（`ldp q, q, [x, #imm]` 的 `imm7 × 16`），即 `S` 的倍数、
/// `-64 * S..=63 * S`
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PairOff<const S: i64>(pub i64);

ranged!([const S: i64] PairOff<S>, i64, 0);

impl<const S: i64> PairOff<S> {
    /// 放得进编码
    pub fn fits(v: i64) -> bool {
        v % S == 0 && (-64..=63).contains(&(v / S))
    }

    fn new(v: i64) -> Option<Self> {
        Self::fits(v).then_some(Self(v))
    }

    fn bad(v: i128) -> String {
        format!("{v} 不是 {S} 的倍数或不在 {}..={} 里", -64 * S, 63 * S)
    }
}

impl<const S: i64> McBits for PairOff<S> {
    const SIGNED: bool = true;

    fn to_bits(&self) -> Option<i64> {
        Self::new(self.0).map(|v| v.0 / S)
    }

    fn from_bits(v: i64) -> Option<Self> {
        Self::new(v * S)
    }
}
