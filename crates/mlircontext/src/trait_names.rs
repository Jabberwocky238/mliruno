/// op trait 的名字（MLIR 的 op trait）。op 宏的 `traits(..)` 引用这些常量；[`Context`](crate::Context)
/// 为每个名字分一个位，按位图判断某个 op 是否有某个 trait。
///
/// 只是名字常量（编译期常量，不是全局变量）；新 trait 在这里加一行。
pub struct Traits;

impl Traits {
    pub const AFFINE_SCOPE: &str = "AffineScope";
    pub const ALWAYS_SPECULATABLE_IMPL_TRAIT: &str = "AlwaysSpeculatableImplTrait";
    pub const ATTR_SIZED_OPERAND_SEGMENTS: &str = "AttrSizedOperandSegments";
    pub const ATTR_SIZED_RESULT_SEGMENTS: &str = "AttrSizedResultSegments";
    pub const AUTOMATIC_ALLOCATION_SCOPE: &str = "AutomaticAllocationScope";
    pub const CONSTANT_LIKE: &str = "ConstantLike";
    pub const ELEMENTWISE: &str = "Elementwise";
    pub const HAS_ONLY_GRAPH_REGION: &str = "HasOnlyGraphRegion";
    pub const HAS_PARALLEL_REGION: &str = "HasParallelRegion";
    pub const HAS_PARENT: &str = "HasParent";
    pub const HAS_RECURSIVE_MEMORY_EFFECTS: &str = "HasRecursiveMemoryEffects";
    pub const IS_COMMUTATIVE: &str = "IsCommutative";
    pub const IS_IDEMPOTENT: &str = "IsIdempotent";
    pub const IS_ISOLATED_FROM_ABOVE: &str = "IsIsolatedFromAbove";
    pub const IS_TERMINATOR: &str = "IsTerminator";
    pub const LINALG_OP: &str = "LinalgOp";
    pub const NO_MEMORY_EFFECT: &str = "NoMemoryEffect";
    pub const NO_REGION_ARGUMENTS: &str = "NoRegionArguments";
    pub const NO_TERMINATOR: &str = "NoTerminator";
    pub const POSSIBLE_TOP_LEVEL_TRANSFORM_OP_TRAIT: &str = "PossibleTopLevelTransformOpTrait";
    pub const RECURSIVELY_SPECULATABLE_IMPL_TRAIT: &str = "RecursivelySpeculatableImplTrait";
    pub const RETURN_LIKE: &str = "ReturnLike";
    pub const SAME_OPERANDS_AND_RESULT_ELEMENT_TYPE: &str = "SameOperandsAndResultElementType";
    pub const SAME_OPERANDS_AND_RESULT_SHAPE: &str = "SameOperandsAndResultShape";
    pub const SAME_OPERANDS_AND_RESULT_TYPE: &str = "SameOperandsAndResultType";
    pub const SAME_OPERANDS_ELEMENT_TYPE: &str = "SameOperandsElementType";
    pub const SAME_OPERANDS_SHAPE: &str = "SameOperandsShape";
    pub const SAME_TYPE_OPERANDS: &str = "SameTypeOperands";
    pub const SCALARIZABLE: &str = "Scalarizable";
    pub const SAME_VARIADIC_OPERAND_SIZE: &str = "SameVariadicOperandSize";
    pub const SAME_VARIADIC_RESULT_SIZE: &str = "SameVariadicResultSize";
    pub const SINGLE_BLOCK: &str = "SingleBlock";
    pub const SINGLE_BLOCK_IMPLICIT_TERMINATOR: &str = "SingleBlockImplicitTerminator";
    pub const SYMBOL_TABLE: &str = "SymbolTable";
    pub const TENSORIZABLE: &str = "Tensorizable";
    pub const TRANSFORM_OP_INTERFACE: &str = "TransformOpInterface";
    pub const VECTORIZABLE: &str = "Vectorizable";
}

/// [`Traits`] 中各名字的固定位号（按上面列出的顺序）：查 trait 时不必经散列表；不在其中的名字返回 `None`
#[inline(always)]
pub(crate) fn known_bit(name: &str) -> Option<u32> {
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
