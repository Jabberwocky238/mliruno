//! 类型：句柄 [`Ty`]、内容 [`TypeData`]、结构化的方言类型 [`TypeTrait`]。
//!
//! 内容里的子类型、属性、名字都是句柄，哈希与比较都是浅的。
//! 句柄不实现 `Ord`：编号随并行调度而不确定，不许进产物次序。

use alloc::boxed::Box;
use core::fmt;

use crate::{Attr, Interners, Sym};

/// 驻留的类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Ty(u32);

/// 预置的类型：编号固定，不用查表
impl Ty {
    pub const NONE: Ty = Ty(0);
    pub const I1: Ty = Ty(1);
    pub const I8: Ty = Ty(2);
    pub const I16: Ty = Ty(3);
    pub const I32: Ty = Ty(4);
    pub const I64: Ty = Ty(5);
    pub const INDEX: Ty = Ty(6);
    pub const F16: Ty = Ty(7);
    pub const BF16: Ty = Ty(8);
    pub const F32: Ty = Ty(9);
    pub const F64: Ty = Ty(10);

    #[inline]
    pub(crate) const fn at(id: u32) -> Self {
        Self(id)
    }

    /// 驻留表给的编号
    #[inline]
    pub const fn index(self) -> u32 {
        self.0
    }
}

/// `none`：op 结构体以 `Default` 建出、类型还没填时的值
impl Default for Ty {
    #[inline]
    fn default() -> Self {
        Ty::NONE
    }
}

/// 关键字枚举：写法 ↔ 变体
macro_rules! keywords {
    ($($(#[$m:meta])* $name:ident { $($var:ident = $s:literal),* $(,)? })*) => {$(
        $(#[$m])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub enum $name { $($var),* }

        impl $name {
            /// 写法
            pub const fn as_str(self) -> &'static str {
                match self { $(Self::$var => $s),* }
            }
        }

        impl fmt::Display for $name {
            #[inline]
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(self.as_str())
            }
        }

        impl core::str::FromStr for $name {
            type Err = ();

            #[inline]
            fn from_str(s: &str) -> Result<Self, ()> {
                match s { $($s => Ok(Self::$var),)* _ => Err(()) }
            }
        }
    )*};
}

keywords! {
    /// 整数类型的符号
    Signedness { Signless = "i", Signed = "si", Unsigned = "ui" }

    /// 有形状的类型是哪一种
    ShapedKind { Tensor = "tensor", MemRef = "memref", Vector = "vector" }

    /// 浮点格式
    FloatKind {
        F4E2M1FN = "f4E2M1FN", F6E2M3FN = "f6E2M3FN", F6E3M2FN = "f6E3M2FN", F8E5M2 = "f8E5M2", F8E4M3 = "f8E4M3",
        F8E4M3FN = "f8E4M3FN", F8E5M2FNUZ = "f8E5M2FNUZ", F8E4M3FNUZ = "f8E4M3FNUZ", F8E4M3B11FNUZ = "f8E4M3B11FNUZ",
        F8E3M4 = "f8E3M4", F8E8M0FNU = "f8E8M0FNU", BF16 = "bf16", F16 = "f16", TF32 = "tf32", F32 = "f32", F64 = "f64",
        F80 = "f80", F128 = "f128",
    }
}

impl FloatKind {
    /// 位宽
    pub const fn bits(self) -> u32 {
        match self {
            FloatKind::F16 | FloatKind::BF16 => 16,
            FloatKind::TF32 => 19,
            FloatKind::F32 => 32,
            FloatKind::F64 => 64,
            FloatKind::F80 => 80,
            FloatKind::F128 => 128,
            FloatKind::F4E2M1FN => 4,
            FloatKind::F6E2M3FN | FloatKind::F6E3M2FN => 6,
            _ => 8,
        }
    }
}

/// 形状的一维
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Dim {
    Static(i64),
    Dynamic,
    /// 可伸缩：`n` 的运行时倍数
    Scalable(i64),
}

/// 类型的内容
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum TypeData {
    Integer { signedness: Signedness, width: u32 },
    Float(FloatKind),
    Index,
    NoneType,
    Token,
    Complex(Ty),
    Tuple(Box<[Ty]>),
    Function { inputs: Box<[Ty]>, results: Box<[Ty]> },
    /// `shape` 为 `None` 是无秩；`extras` 是布局、内存空间、编码等
    Shaped { kind: ShapedKind, shape: Option<Box<[Dim]>>, elem: Ty, extras: Box<[Attr]> },
    /// 方言类型 `!方言.名字<参数, ..>`：`name` 带方言前缀，参数都是属性（类型参数为 [`AttrData::Type`](crate::AttrData::Type)）
    Extended { name: Sym, params: Box<[Attr]> },
}

impl TypeData {
    /// 宽度为 `w` 的整数（不论符号；`index` 不算）
    #[inline]
    pub fn is_int(&self, w: u32) -> bool {
        matches!(self, TypeData::Integer { width, .. } if *width == w)
    }

    /// 浮点的种类
    #[inline]
    pub fn float(&self) -> Option<FloatKind> {
        match self {
            TypeData::Float(k) => Some(*k),
            _ => None,
        }
    }

    /// 有形状（tensor / memref / vector）
    #[inline]
    pub fn is_shaped(&self) -> bool {
        matches!(self, TypeData::Shaped { .. })
    }
}

/// 预置的类型，次序即 [`Ty`] 常量的编号
pub(crate) const PRESETS: [(Ty, TypeData); 11] = [
    (Ty::NONE, TypeData::NoneType),
    (Ty::I1, TypeData::Integer { signedness: Signedness::Signless, width: 1 }),
    (Ty::I8, TypeData::Integer { signedness: Signedness::Signless, width: 8 }),
    (Ty::I16, TypeData::Integer { signedness: Signedness::Signless, width: 16 }),
    (Ty::I32, TypeData::Integer { signedness: Signedness::Signless, width: 32 }),
    (Ty::I64, TypeData::Integer { signedness: Signedness::Signless, width: 64 }),
    (Ty::INDEX, TypeData::Index),
    (Ty::F16, TypeData::Float(FloatKind::F16)),
    (Ty::BF16, TypeData::Float(FloatKind::BF16)),
    (Ty::F32, TypeData::Float(FloatKind::F32)),
    (Ty::F64, TypeData::Float(FloatKind::F64)),
];

/// 预置的类型直接给句柄，不查表
#[inline]
pub(crate) fn preset(data: &TypeData) -> Option<Ty> {
    Some(match *data {
        TypeData::NoneType => Ty::NONE,
        TypeData::Index => Ty::INDEX,
        TypeData::Integer { signedness: Signedness::Signless, width } => match width {
            1 => Ty::I1,
            8 => Ty::I8,
            16 => Ty::I16,
            32 => Ty::I32,
            64 => Ty::I64,
            _ => return None,
        },
        TypeData::Float(FloatKind::F16) => Ty::F16,
        TypeData::Float(FloatKind::BF16) => Ty::BF16,
        TypeData::Float(FloatKind::F32) => Ty::F32,
        TypeData::Float(FloatKind::F64) => Ty::F64,
        _ => return None,
    })
}

/// 结构化的方言类型（`!llvm.array<4 x i32>` 读成长度与元素类型）
pub trait TypeTrait: Sized {
    /// 所属方言的命名空间（`llvm.array` 的 `llvm`）
    const DIALECT: &str;
    /// 名字，不含方言前缀（`array`）
    const NAME: &str;

    /// 从类型的内容取出；不是本类型或参数不合法为 `None`
    fn from_type(t: &TypeData, itn: &Interners) -> Option<Self>;

    /// 类型的内容，与 [`from_type`](Self::from_type) 成对
    fn to_type(&self, itn: &Interners) -> TypeData;

    /// 从句柄取出
    #[inline]
    fn of(t: Ty, itn: &Interners) -> Option<Self> {
        Self::from_type(itn.ty_data(t), itn)
    }

    /// 驻留后的句柄
    #[inline]
    fn ty(&self, itn: &Interners) -> Ty {
        itn.ty(self.to_type(itn))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::AttrData;

    /// 写法读得回；不认得的、大小写不对的读不出
    #[test]
    fn keywords_round_trip() {
        for k in [FloatKind::F8E4M3B11FNUZ, FloatKind::BF16, FloatKind::F128] {
            assert_eq!(k.as_str().parse(), Ok(k));
        }
        assert_eq!("ui".parse(), Ok(Signedness::Unsigned));
        assert_eq!("F32".parse::<FloatKind>(), Err(()));
        assert_eq!("matrix".parse::<ShapedKind>(), Err(()));
    }

    /// `!t.array<len, elem>`
    #[derive(Debug, PartialEq)]
    struct Array {
        len: i64,
        elem: Ty,
    }

    impl TypeTrait for Array {
        const DIALECT: &str = "t";
        const NAME: &str = "array";

        fn from_type(t: &TypeData, itn: &Interners) -> Option<Self> {
            let TypeData::Extended { name, params } = t else { return None };
            let [len, elem] = **params else { return None };
            let AttrData::Type(elem) = *itn.attr_data(elem) else { return None };
            (itn.sym_str(*name) == "t.array").then_some(Self { len: itn.attr_data(len).as_i64()?, elem })
        }

        fn to_type(&self, itn: &Interners) -> TypeData {
            TypeData::Extended { name: itn.sym("t.array"), params: Box::from([itn.attr(AttrData::int(self.len.into(), None)), itn.attr(AttrData::Type(self.elem))]) }
        }
    }

    /// 互转成对；别的类型、同名而参数个数或种类不对的都读不出
    #[test]
    fn type_round_trips() {
        let itn = Interners::default();
        let a = Array { len: 4, elem: Ty::I32 };
        let t = a.ty(&itn);
        assert_eq!(Array::of(t, &itn), Some(a));
        assert_eq!(Array::of(Ty::I32, &itn), None);
        let made = |name: &str, params: &[Attr]| itn.ty(TypeData::Extended { name: itn.sym(name), params: Box::from(params) });
        let (four, elem) = (itn.attr(AttrData::int(4, None)), itn.attr(AttrData::Type(Ty::I32)));
        assert_eq!(made("t.array", &[four, elem]), t);
        assert_eq!(Array::of(made("t.vec", &[four, elem]), &itn), None);
        assert_eq!(Array::of(made("t.array", &[four]), &itn), None);
        assert_eq!(Array::of(made("t.array", &[elem, four]), &itn), None);
    }
}
