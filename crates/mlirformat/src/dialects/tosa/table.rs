#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `tosa.table`: Table lookup operator.
///
/// Table lookup operation. For int8_t TABLE operation, perform a 256 entry
/// table lookup returning an int8_t value. For int16_t tables, the int16_t
/// input is treated as a fixed-point 9.7 value. The most significant 9 bits
/// are used to index into the table. The fractional 7 bits are used to
/// interpolate based on table[index] and table[index+1]. For int16_t inputs,
/// the TABLE operator returns a 16.7 interpolated value in an int32_t. This
/// value can then be input to the RESCALE operator to scale to the required
/// output data type. Note that int16_t table has 513 values to handle
/// table[index+1] when index=511.
///
/// An int16_t to int16_t table lookup can be constructed in TOSA as follows:
/// * Use the TABLE operator to produce a fixed point 16.7 interpolated result
/// * Use RESCALE (in_t=int32_t, out_t=int16_t, scale=1<<14, shift=21) to
///   scale the output to int16_t range (or alternate scale as required)
///
/// This operation is not pure. Undefined behaviour may occur if the calculated
/// slope is out of range.
#[mlir::op("tosa.table", format = "$input1 `,` $table attr-dict `:` functional-type($input1 $table, $output)", results(output), traits(TosaOp, TosaResolvableShapeOperands), effects(), kinds(operands = [K::Tensor, K::Tensor], results = [K::Tensor]))]
pub struct TableOp<'a> {
    #[slot(input1_ty)]
    pub input1: ValueId,
    #[slot(table_ty)]
    pub table: ValueId,
    pub input1_ty: Type<'a>,
    pub table_ty: Type<'a>,
    pub output: Type<'a>,
}
