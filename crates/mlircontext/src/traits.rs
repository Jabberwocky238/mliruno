//! - 结构化的类型与属性 [`TypeTrait`] / [`AttrTrait`]：与原始数据互转，和 [`Op`](crate::Op) 对 [`Operation`](crate::Operation)
//!   的关系一样。只管"是什么、怎么互转"；行为不放在这里。
//! - op trait 的名字 [`Traits`]。

use crate::{Attr, AttrData, Interners, Ty, TypeData};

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

/// 结构化的属性（`#llvm.linkage<internal>`、`affine_map<..>`）
pub trait AttrTrait: Sized {
    /// 所属方言的命名空间；内建属性为 `builtin`
    const DIALECT: &str;
    /// 名字，不含方言前缀
    const NAME: &str;

    /// 从属性的内容取出；不是本属性或参数不合法为 `None`
    fn from_attr(a: &AttrData, itn: &Interners) -> Option<Self>;

    /// 属性的内容，与 [`from_attr`](Self::from_attr) 成对
    fn to_attr(&self, itn: &Interners) -> AttrData;

    /// 从句柄取出
    #[inline]
    fn of(a: Attr, itn: &Interners) -> Option<Self> {
        Self::from_attr(itn.attr_data(a), itn)
    }

    /// 驻留后的句柄
    #[inline]
    fn attr(&self, itn: &Interners) -> Attr {
        itn.attr(self.to_attr(itn))
    }
}

/// op trait 的名字
pub type TraitNameType = str;

/// op trait 的名字（MLIR 的 op trait）。op 宏的 `traits(..)` 引用这些常量；[`Context`](crate::Context)
/// 为每个名字分一个位，按位图判断某个 op 是否有某个 trait。
///
/// 只是名字常量（编译期常量，不是全局变量）；新 trait 在这里加一行。
pub struct Traits;

impl Traits {
    pub const AFFINE_SCOPE: &TraitNameType = "AffineScope";
    pub const ALWAYS_SPECULATABLE_IMPL_TRAIT: &TraitNameType = "AlwaysSpeculatableImplTrait";
    pub const ATTR_SIZED_OPERAND_SEGMENTS: &TraitNameType = "AttrSizedOperandSegments";
    pub const ATTR_SIZED_RESULT_SEGMENTS: &TraitNameType = "AttrSizedResultSegments";
    pub const AUTOMATIC_ALLOCATION_SCOPE: &TraitNameType = "AutomaticAllocationScope";
    pub const CONSTANT_LIKE: &TraitNameType = "ConstantLike";
    pub const ELEMENTWISE: &TraitNameType = "Elementwise";
    pub const HAS_ONLY_GRAPH_REGION: &TraitNameType = "HasOnlyGraphRegion";
    pub const HAS_PARALLEL_REGION: &TraitNameType = "HasParallelRegion";
    pub const HAS_PARENT: &TraitNameType = "HasParent";
    pub const HAS_RECURSIVE_MEMORY_EFFECTS: &TraitNameType = "HasRecursiveMemoryEffects";
    pub const IS_COMMUTATIVE: &TraitNameType = "IsCommutative";
    pub const IS_IDEMPOTENT: &TraitNameType = "IsIdempotent";
    pub const IS_ISOLATED_FROM_ABOVE: &TraitNameType = "IsIsolatedFromAbove";
    pub const IS_TERMINATOR: &TraitNameType = "IsTerminator";
    pub const LINALG_OP: &TraitNameType = "LinalgOp";
    pub const NO_MEMORY_EFFECT: &TraitNameType = "NoMemoryEffect";
    pub const NO_REGION_ARGUMENTS: &TraitNameType = "NoRegionArguments";
    pub const NO_TERMINATOR: &TraitNameType = "NoTerminator";
    pub const POSSIBLE_TOP_LEVEL_TRANSFORM_OP_TRAIT: &TraitNameType = "PossibleTopLevelTransformOpTrait";
    pub const RECURSIVELY_SPECULATABLE_IMPL_TRAIT: &TraitNameType = "RecursivelySpeculatableImplTrait";
    pub const RETURN_LIKE: &TraitNameType = "ReturnLike";
    pub const SAME_OPERANDS_AND_RESULT_ELEMENT_TYPE: &TraitNameType = "SameOperandsAndResultElementType";
    pub const SAME_OPERANDS_AND_RESULT_SHAPE: &TraitNameType = "SameOperandsAndResultShape";
    pub const SAME_OPERANDS_AND_RESULT_TYPE: &TraitNameType = "SameOperandsAndResultType";
    pub const SAME_OPERANDS_ELEMENT_TYPE: &TraitNameType = "SameOperandsElementType";
    pub const SAME_OPERANDS_SHAPE: &TraitNameType = "SameOperandsShape";
    pub const SAME_TYPE_OPERANDS: &TraitNameType = "SameTypeOperands";
    pub const SCALARIZABLE: &TraitNameType = "Scalarizable";
    pub const SAME_VARIADIC_OPERAND_SIZE: &TraitNameType = "SameVariadicOperandSize";
    pub const SAME_VARIADIC_RESULT_SIZE: &TraitNameType = "SameVariadicResultSize";
    pub const SINGLE_BLOCK: &TraitNameType = "SingleBlock";
    pub const SINGLE_BLOCK_IMPLICIT_TERMINATOR: &TraitNameType = "SingleBlockImplicitTerminator";
    pub const SYMBOL_TABLE: &TraitNameType = "SymbolTable";
    pub const TENSORIZABLE: &TraitNameType = "Tensorizable";
    pub const TRANSFORM_OP_INTERFACE: &TraitNameType = "TransformOpInterface";
    pub const VECTORIZABLE: &TraitNameType = "Vectorizable";
}

/// [`Traits`] 中各名字的固定位号（按上面列出的顺序）：查 trait 时不必经散列表；不在其中的名字返回 `None`
#[inline(always)]
pub(crate) fn known_bit(name: &TraitNameType) -> Option<u32> {
    match name {
        "AffineScope" => Some(0),
        "AlwaysSpeculatableImplTrait" => Some(1),
        "AttrSizedOperandSegments" => Some(2),
        "AttrSizedResultSegments" => Some(3),
        "AutomaticAllocationScope" => Some(4),
        "ConstantLike" => Some(5),
        "Elementwise" => Some(6),
        "HasOnlyGraphRegion" => Some(7),
        "HasParallelRegion" => Some(8),
        "HasParent" => Some(9),
        "HasRecursiveMemoryEffects" => Some(10),
        "IsCommutative" => Some(11),
        "IsIdempotent" => Some(12),
        "IsIsolatedFromAbove" => Some(13),
        "IsTerminator" => Some(14),
        "LinalgOp" => Some(15),
        "NoMemoryEffect" => Some(16),
        "NoRegionArguments" => Some(17),
        "NoTerminator" => Some(18),
        "PossibleTopLevelTransformOpTrait" => Some(19),
        "RecursivelySpeculatableImplTrait" => Some(20),
        "ReturnLike" => Some(21),
        "SameOperandsAndResultElementType" => Some(22),
        "SameOperandsAndResultShape" => Some(23),
        "SameOperandsAndResultType" => Some(24),
        "SameOperandsElementType" => Some(25),
        "SameOperandsShape" => Some(26),
        "SameTypeOperands" => Some(27),
        "Scalarizable" => Some(28),
        "SameVariadicOperandSize" => Some(29),
        "SameVariadicResultSize" => Some(30),
        "SingleBlock" => Some(31),
        "SingleBlockImplicitTerminator" => Some(32),
        "SymbolTable" => Some(33),
        "Tensorizable" => Some(34),
        "TransformOpInterface" => Some(35),
        "Vectorizable" => Some(36),
        _ => None,
    }
}

/// [`known_bit`] 用掉的位数：其余名字的位号从这里往后分
pub(crate) const KNOWN_BITS: u32 = 37;

#[cfg(test)]
mod tests {
    use alloc::boxed::Box;
    use alloc::vec::Vec;

    use super::*;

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

    /// 三处名单一致：`Traits` 的常量、`known_bit` 的位号、`KNOWN_BITS`。名单从源码里取，哪处漏改都会报错
    #[test]
    fn trait_name_lists_agree() {
        let src = include_str!("traits.rs").split("#[cfg(test)]").next().unwrap();
        let quoted = |l: &'static str| l.split('"').nth(1);
        let consts: Vec<_> = src.lines().filter(|l| l.contains(": &TraitNameType = \"")).filter_map(quoted).collect();
        let arms: Vec<_> = src.lines().filter(|l| l.contains("\" => Some(")).filter_map(quoted).collect();
        assert!(consts.contains(&Traits::IS_TERMINATOR), "没有从源码里取到常量");
        for name in &consts {
            assert!(known_bit(name).is_some(), "`{name}` 有常量，known_bit 里没有");
        }
        // 位号恰好是 0..KNOWN_BITS：多了、少了、重复了都不等
        let mut bits: Vec<_> = arms.iter().filter_map(|n| known_bit(n)).collect();
        bits.sort_unstable();
        assert!(bits.iter().copied().eq(0..KNOWN_BITS), "known_bit 的位号应当恰好是 0..{KNOWN_BITS}：{bits:?}");
        assert_eq!(consts.len(), arms.len(), "known_bit 里有的名字没有常量，或常量重名");
        assert_eq!(known_bit("VendorFoo"), None);
    }
}
