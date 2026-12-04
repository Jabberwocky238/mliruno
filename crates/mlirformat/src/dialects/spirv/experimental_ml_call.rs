#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.ExperimentalML.Call`: Call an Arm experimental ML operation.
///
/// Calls an operation encoded using the Arm.ExperimentalMLOperations extended
/// instruction set. The `opcode` attribute is serialized as the operation
/// opcode literal integer operand of CALL.
#[mlir::op("spirv.ExperimentalML.Call", format = "`opcode` `=` $opcode `,` $parameters attr-dict `:` functional-type($parameters, $output)", results(output), ods("opcode" = C::Int { width: 32, sign: Sign::Signless, min: None, cases: None }))]
pub struct ExperimentalMLCallOp<'a> {
    #[slot(parameters_ty)]
    pub parameters: Vec<ValueId>,
    #[attr(int = "i32")]
    pub opcode: Attribute<'a>,
    pub parameters_ty: Vec<Type<'a>>,
    pub output: Type<'a>,
}
