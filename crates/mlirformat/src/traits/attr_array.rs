//! 数组属性的种类（上游 `CommonAttrConstraints.td`）：`ArrayAttr` 一族与稠密数组。

use alloc::{format, string::String};
use core::marker::PhantomData;

use mlircontext::{Attr, AttrData, Interners, Signedness};

use super::attr_constraint::AttrConstraint;
use super::attr_scalar::{AffineMapAttr, BoolAttr, DictionaryAttr, FlatSymbolRefAttr, StrAttr, SymbolRefAttr, TypeAttr, int_of};

/// `ArrayAttr`
pub struct ArrayAttr;

impl AttrConstraint for ArrayAttr {
    fn holds(itn: &Interners, a: Attr) -> bool {
        matches!(itn.attr_data(a), AttrData::Array(_))
    }

    fn summary() -> String {
        String::from("array attribute")
    }
}

/// `I32ArrayAttr` / `I64ArrayAttr`：元素都是该位宽整数属性的数组
pub struct IntArrayAttr<const W: u32>;

impl<const W: u32> AttrConstraint for IntArrayAttr<W> {
    /// 存储类 `ArrayAttr`
    fn kind_holds(itn: &Interners, a: Attr) -> bool {
        matches!(itn.attr_data(a), AttrData::Array(_))
    }

    fn holds(itn: &Interners, a: Attr) -> bool {
        matches!(itn.attr_data(a), AttrData::Array(xs) if xs.iter().all(|&x| int_of(itn, x, Signedness::Signless, W)))
    }

    fn summary() -> String {
        format!("{W}-bit integer array attribute")
    }
}

pub type I32ArrayAttr = IntArrayAttr<32>;
pub type I64ArrayAttr = IntArrayAttr<64>;

/// `DenseI<w>ArrayAttr`（`DenseBoolArrayAttr` 即 `DenseIntArrayAttr<1>`）
pub struct DenseIntArrayAttr<const W: u32>;

impl<const W: u32> AttrConstraint for DenseIntArrayAttr<W> {
    fn holds(itn: &Interners, a: Attr) -> bool {
        matches!(itn.attr_data(a), AttrData::DenseArray { elem, .. } if itn.ty_data(*elem).is_int(W))
    }

    fn summary() -> String {
        format!("i{W} dense array attribute")
    }
}

pub type DenseBoolArrayAttr = DenseIntArrayAttr<1>;
pub type DenseI8ArrayAttr = DenseIntArrayAttr<8>;
pub type DenseI16ArrayAttr = DenseIntArrayAttr<16>;
pub type DenseI32ArrayAttr = DenseIntArrayAttr<32>;
pub type DenseI64ArrayAttr = DenseIntArrayAttr<64>;

/// `TypedArrayAttrBase<元素, "名字">` 一族：元素都满足 `E` 的数组；`N` 选名字（见各别名）
pub struct TypedArrayAttr<E, const N: u8>(PhantomData<E>);

impl<E: AttrConstraint, const N: u8> AttrConstraint for TypedArrayAttr<E, N> {
    /// 存储类 `ArrayAttr`
    fn kind_holds(itn: &Interners, a: Attr) -> bool {
        matches!(itn.attr_data(a), AttrData::Array(_))
    }

    fn holds(itn: &Interners, a: Attr) -> bool {
        matches!(itn.attr_data(a), AttrData::Array(xs) if xs.iter().all(|&x| E::holds(itn, x)))
    }

    fn summary() -> String {
        String::from(match N {
            0 => "string array attribute",
            1 => "type array attribute",
            2 => "symbol ref array attribute",
            3 => "flat symbol ref array attribute",
            4 => "1-bit boolean array attribute",
            5 => "AffineMap array attribute",
            6 => "Array of dictionary attributes",
            _ => "Array of 64-bit integer array attributes",
        })
    }
}

pub type StrArrayAttr = TypedArrayAttr<StrAttr, 0>;
pub type TypeArrayAttr = TypedArrayAttr<TypeAttr, 1>;
pub type SymbolRefArrayAttr = TypedArrayAttr<SymbolRefAttr, 2>;
pub type FlatSymbolRefArrayAttr = TypedArrayAttr<FlatSymbolRefAttr, 3>;
pub type BoolArrayAttr = TypedArrayAttr<BoolAttr, 4>;
pub type AffineMapArrayAttr = TypedArrayAttr<AffineMapAttr, 5>;
pub type DictArrayAttr = TypedArrayAttr<DictionaryAttr, 6>;
pub type IndexListArrayAttr = TypedArrayAttr<I64ArrayAttr, 7>;
