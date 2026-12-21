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
        "AtMostOneChildOf" => Some(2),
        "AtMostOneOpMatcherOpTrait" => Some(3),
        "AttrSizedOperandSegments" => Some(4),
        "AttrSizedResultSegments" => Some(5),
        "AutomaticAllocationScope" => Some(6),
        "ConditionallySpeculatable" => Some(7),
        "ConstantExprOpTrait" => Some(8),
        "ConstantExpressionInitializerOpTrait" => Some(9),
        "ConstantLike" => Some(10),
        "DistinctObjectsTrait" => Some(11),
        "Elementwise" => Some(12),
        "FunctionalStyleTransformOpTrait" => Some(13),
        "HasAncestor" => Some(14),
        "HasDefaultDLTIDataLayout" => Some(15),
        "HasOnlyGraphRegion" => Some(16),
        "HasParallelRegion" => Some(17),
        "HasParent" => Some(18),
        "HasRecursiveMemoryEffects" => Some(19),
        "IsCommutative" => Some(20),
        "IsIdempotent" => Some(21),
        "IsIsolatedFromAbove" => Some(22),
        "IsTerminator" => Some(23),
        "LinalgOp" => Some(24),
        "MemRefsNormalizable" => Some(25),
        "NVVMRequiresSM" => Some(26),
        "NavigationTransformOpTrait" => Some(27),
        "NoMemoryEffect" => Some(28),
        "NoRegionArguments" => Some(29),
        "NoTerminator" => Some(30),
        "ParamProducerTransformOpTrait" => Some(31),
        "PossibleTopLevelTransformOpTrait" => Some(32),
        "RecursivelySpeculatableImplTrait" => Some(33),
        "ReportTrackingListenerFailuresOpTrait" => Some(34),
        "ResultsAreFloatLike" => Some(35),
        "ResultsBroadcastableShape" => Some(36),
        "ReturnLike" => Some(37),
        "SameOperandsAndResultElementType" => Some(38),
        "SameOperandsAndResultRank" => Some(39),
        "SameOperandsAndResultShape" => Some(40),
        "SameOperandsAndResultType" => Some(41),
        "SameOperandsElementType" => Some(42),
        "SameOperandsShape" => Some(43),
        "SameTypeOperands" => Some(44),
        "Scalarizable" => Some(45),
        "SameVariadicOperandSize" => Some(46),
        "SameVariadicResultSize" => Some(47),
        "SignedOp" => Some(48),
        "SingleBlock" => Some(49),
        "SingleBlockImplicitTerminator" => Some(50),
        "SingleOpMatcherOpTrait" => Some(51),
        "StageWithSortSparseOp" => Some(52),
        "SymbolTable" => Some(53),
        "Tensorizable" => Some(54),
        "TokenProducerTrait" => Some(55),
        "TosaElementwiseOperator" => Some(56),
        "TosaOp" => Some(57),
        "TosaResolvableShapeOperands" => Some(58),
        "TosaShapeOperator" => Some(59),
        "TosaShapeOperatorWithSameRanks" => Some(60),
        "TransformEachOpTrait" => Some(61),
        "UnsignedOp" => Some(62),
        "UsableInSpecConstantOp" => Some(63),
        "Vectorizable" => Some(64),
        "X86IntrinsicOp" => Some(65),
        "TransformOpInterface" => Some(66),
        _ => None,
    }
}

/// [`known_bit`] 用掉的位数：其余名字的位号从这里往后分
pub(crate) const KNOWN_BITS: u32 = 67;
