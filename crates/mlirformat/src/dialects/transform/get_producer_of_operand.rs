#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `transform.get_producer_of_operand`: Get handle to the producer of this operation's operand number
///
/// The handle defined by this Transform op corresponds to operation that
/// produces the SSA value defined by the `target` and `operand_number`
/// arguments. If the origin of the SSA value is not an operations (i.e. it is
/// a block argument), the transform produces a silenceable failure.
/// The return handle points to only the subset of successfully produced
/// computational operations, which can be empty.
#[mlir::op("transform.get_producer_of_operand", format = "$target `[` $operand_number `]` attr-dict `:` functional-type($target, $producer)", results(producer), traits(NavigationTransformOpTrait), effects(custom), ods("operand_number" = C::Int { width: 64, sign: Sign::Signless, min: None, cases: None }))]
pub struct GetProducerOfOperand<'a> {
    #[slot(target_ty)]
    pub target: ValueId,
    #[attr(int = "i64")]
    pub operand_number: Attribute<'a>,
    pub target_ty: Type<'a>,
    pub producer: Type<'a>,
}
