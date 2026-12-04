#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `acc.detach`: Represents acc detach semantics - reverse of attach.
///
/// - `accVar`: The acc variable. This is the link from the data-entry
/// operation used.
/// - `bounds`: Used when copying just slice of array or array's bounds are not
/// encoded in type. They are in rank order where rank 0 is inner-most dimension.
/// - `asyncOperands` and `asyncOperandsDeviceType`:
/// pair-wise lists of the async clause values associated with device_type's.
/// - `asyncOnly`: a list of device_type's for which async clause
/// does not specify a value (default is acc_async_noval - OpenACC 3.3 2.16.1).
/// - `dataClause`: Keeps track of the data clause the user used. This is because
/// the acc operations are decomposed. So a 'copy' clause is decomposed to both
/// `acc.copyin` and `acc.copyout` operations, but both have dataClause that
/// specifies `acc_copy` in this field.
/// - `structured`: Flag to note whether this is associated with structured region
/// (parallel, kernels, data) or unstructured (enter data, exit data). This is
/// important due to spec specifically calling out structured and dynamic reference
/// counters (2.6.7).
/// - `implicit`: Whether this is an implicitly generated operation, such as copies
/// done to satisfy "Variables with Implicitly Determined Data Attributes" in 2.6.2.
/// - `modifiers`: Keeps track of the data clause modifiers (eg zero, always, etc)
/// - `name`: Holds the name of variable as specified in user clause (including bounds).
///
/// The async values attached to the data exit operation imply that the data
/// action applies to all device types specified by the device_type clauses
/// using the activity queues on these devices as defined by the async values.
#[mlir::op(
    "acc.detach",
    format = "custom<AccVar>($accVar, type($accVar)) (`bounds` `(` $bounds^ `)`)? (`async` `` custom<DeviceTypeOperandsWithKeywordOnly>($asyncOperands, type($asyncOperands), $asyncOperandsDeviceType, $asyncOnly)^)? attr-dict",
    traits(AttrSizedOperandSegments),
    effects(custom),
    ods(
        "dataClause" = C::DialectCases(
            "acc.data_clause",
            Pick::OneOf(&[
                "acc_copyin",
                "acc_copyin_readonly",
                "acc_copy",
                "acc_copyout",
                "acc_copyout_zero",
                "acc_present",
                "acc_create",
                "acc_create_zero",
                "acc_delete",
                "acc_attach",
                "acc_detach",
                "acc_no_create",
                "acc_private",
                "acc_firstprivate",
                "acc_deviceptr",
                "acc_getdeviceptr",
                "acc_update_host",
                "acc_update_self",
                "acc_update_device",
                "acc_use_device",
                "acc_reduction",
                "acc_declare_device_resident",
                "acc_declare_link",
                "acc_cache",
                "acc_cache_readonly"
            ])
        ),
        "structured" = C::Bool,
        "implicit" = C::Bool,
        "modifiers" = C::Dialect("acc.data_clause_modifier"),
        "name" = C::Str
    ),
    types(
        "bounds" = Tp::Dialect("acc.data_bounds_ty"),
        "asyncOperands" = Tp::Or(&[
            Tp::Int(
                None,
                None
            ),
            Tp::Index
        ])
    )
)]
pub struct DetachOp<'a> {
    #[slot(acc_var_ty, name = "accVar")]
    pub acc_var: ValueId,
    #[slot(bounds_ty)]
    pub bounds: Vec<ValueId>,
    #[slot(async_operands_ty, name = "asyncOperands")]
    pub async_operands: Vec<ValueId>,
    #[attr(name = "asyncOperandsDeviceType")]
    pub async_operands_device_type: Option<Attribute<'a>>,
    #[attr(name = "asyncOnly")]
    pub async_only: Option<Attribute<'a>>,
    #[attr(name = "dataClause", dialect = "acc<data_clause", default = "acc_detach")]
    pub data_clause: Option<Attribute<'a>>,
    #[attr(default = "true")]
    pub structured: Option<Attribute<'a>>,
    #[attr(default = "false")]
    pub implicit: Option<Attribute<'a>>,
    #[attr(dialect = "acc<data_clause_modifier", default = "none")]
    pub modifiers: Option<Attribute<'a>>,
    pub name: Option<Attribute<'a>>,
    pub acc_var_ty: Type<'a>,
    #[dtype(is = "!acc.data_bounds_ty")]
    pub bounds_ty: Type<'a>,
    pub async_operands_ty: Vec<Type<'a>>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept detach_upstream {
            input: r#"func.func @testexitdataop(%a: !llvm.ptr) -> () {
  %ifCond = arith.constant true
  %i64Value = arith.constant 1 : i64
  %i32Value = arith.constant 1 : i32
  %idxValue = arith.constant 1 : index

  %0 = acc.getdeviceptr varPtr(%a : !llvm.ptr) varType(f64) -> !llvm.ptr
  acc.exit_data dataOperands(%0 : !llvm.ptr)
  acc.copyout accPtr(%0 : !llvm.ptr) to varPtr(%a : !llvm.ptr) varType(f64)

  %1 = acc.getdeviceptr varPtr(%a : !llvm.ptr) varType(f64) -> !llvm.ptr
  acc.exit_data dataOperands(%1 : !llvm.ptr)
  acc.delete accPtr(%1 : !llvm.ptr)

  %2 = acc.getdeviceptr varPtr(%a : !llvm.ptr) varType(f64) -> !llvm.ptr
  acc.exit_data async dataOperands(%2 : !llvm.ptr) attributes {finalize}
  acc.delete accPtr(%2 : !llvm.ptr)

  %3 = acc.getdeviceptr varPtr(%a : !llvm.ptr) varType(f64) -> !llvm.ptr
  acc.exit_data dataOperands(%3 : !llvm.ptr)
  acc.detach accPtr(%3 : !llvm.ptr)

  %4 = acc.getdeviceptr varPtr(%a : !llvm.ptr) varType(f64) -> !llvm.ptr
  acc.exit_data async dataOperands(%4 : !llvm.ptr)
  acc.copyout accPtr(%4 : !llvm.ptr) to varPtr(%a : !llvm.ptr) varType(f64)

  %5 = acc.getdeviceptr varPtr(%a : !llvm.ptr) varType(f64) -> !llvm.ptr
  acc.exit_data wait dataOperands(%5 : !llvm.ptr)
  acc.delete accPtr(%5 : !llvm.ptr)

  %6 = acc.getdeviceptr varPtr(%a : !llvm.ptr) varType(f64) -> !llvm.ptr
  acc.exit_data async(%i64Value : i64) dataOperands(%6 : !llvm.ptr)
  acc.copyout accPtr(%6 : !llvm.ptr) to varPtr(%a : !llvm.ptr) varType(f64)

  %7 = acc.getdeviceptr varPtr(%a : !llvm.ptr) varType(f64) -> !llvm.ptr
  acc.exit_data dataOperands(%7 : !llvm.ptr) async(%i64Value : i64)
  acc.copyout accPtr(%7 : !llvm.ptr) to varPtr(%a : !llvm.ptr) varType(f64)

  %8 = acc.getdeviceptr varPtr(%a : !llvm.ptr) varType(f64) -> !llvm.ptr
  acc.exit_data if(%ifCond) dataOperands(%8 : !llvm.ptr)
  acc.copyout accPtr(%8 : !llvm.ptr) to varPtr(%a : !llvm.ptr) varType(f64)

  %9 = acc.getdeviceptr varPtr(%a : !llvm.ptr) varType(f64) -> !llvm.ptr
  acc.exit_data wait_devnum(%i64Value: i64) wait(%i32Value, %idxValue : i32, index) dataOperands(%9 : !llvm.ptr)
  acc.copyout accPtr(%9 : !llvm.ptr) to varPtr(%a : !llvm.ptr) varType(f64)

  return
}
"#,
            custom: r#"module {
  func.func @testexitdataop(%arg0: !llvm.ptr) {
    %true = arith.constant true
    %c1_i64 = arith.constant 1 : i64
    %c1_i32 = arith.constant 1 : i32
    %c1 = arith.constant 1 : index
    %0 = acc.getdeviceptr varPtr(%arg0 : !llvm.ptr) varType(f64) -> !llvm.ptr
    acc.exit_data dataOperands(%0 : !llvm.ptr)
    acc.copyout accPtr(%0 : !llvm.ptr) to varPtr(%arg0 : !llvm.ptr) varType(f64)
    %1 = acc.getdeviceptr varPtr(%arg0 : !llvm.ptr) varType(f64) -> !llvm.ptr
    acc.exit_data dataOperands(%1 : !llvm.ptr)
    acc.delete accPtr(%1 : !llvm.ptr)
    %2 = acc.getdeviceptr varPtr(%arg0 : !llvm.ptr) varType(f64) -> !llvm.ptr
    acc.exit_data async dataOperands(%2 : !llvm.ptr) attributes {finalize}
    acc.delete accPtr(%2 : !llvm.ptr)
    %3 = acc.getdeviceptr varPtr(%arg0 : !llvm.ptr) varType(f64) -> !llvm.ptr
    acc.exit_data dataOperands(%3 : !llvm.ptr)
    acc.detach accPtr(%3 : !llvm.ptr)
    %4 = acc.getdeviceptr varPtr(%arg0 : !llvm.ptr) varType(f64) -> !llvm.ptr
    acc.exit_data async dataOperands(%4 : !llvm.ptr)
    acc.copyout accPtr(%4 : !llvm.ptr) to varPtr(%arg0 : !llvm.ptr) varType(f64)
    %5 = acc.getdeviceptr varPtr(%arg0 : !llvm.ptr) varType(f64) -> !llvm.ptr
    acc.exit_data wait dataOperands(%5 : !llvm.ptr)
    acc.delete accPtr(%5 : !llvm.ptr)
    %6 = acc.getdeviceptr varPtr(%arg0 : !llvm.ptr) varType(f64) -> !llvm.ptr
    acc.exit_data async(%c1_i64 : i64) dataOperands(%6 : !llvm.ptr)
    acc.copyout accPtr(%6 : !llvm.ptr) to varPtr(%arg0 : !llvm.ptr) varType(f64)
    %7 = acc.getdeviceptr varPtr(%arg0 : !llvm.ptr) varType(f64) -> !llvm.ptr
    acc.exit_data async(%c1_i64 : i64) dataOperands(%7 : !llvm.ptr)
    acc.copyout accPtr(%7 : !llvm.ptr) to varPtr(%arg0 : !llvm.ptr) varType(f64)
    %8 = acc.getdeviceptr varPtr(%arg0 : !llvm.ptr) varType(f64) -> !llvm.ptr
    acc.exit_data if(%true) dataOperands(%8 : !llvm.ptr)
    acc.copyout accPtr(%8 : !llvm.ptr) to varPtr(%arg0 : !llvm.ptr) varType(f64)
    %9 = acc.getdeviceptr varPtr(%arg0 : !llvm.ptr) varType(f64) -> !llvm.ptr
    acc.exit_data wait_devnum(%c1_i64 : i64) wait(%c1_i32, %c1 : i32, index) dataOperands(%9 : !llvm.ptr)
    acc.copyout accPtr(%9 : !llvm.ptr) to varPtr(%arg0 : !llvm.ptr) varType(f64)
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!llvm.ptr) -> (), sym_name = "testexitdataop"}> ({
  ^bb0(%arg0: !llvm.ptr):
    %0 = "arith.constant"() <{value = true}> : () -> i1
    %1 = "arith.constant"() <{value = 1 : i64}> : () -> i64
    %2 = "arith.constant"() <{value = 1 : i32}> : () -> i32
    %3 = "arith.constant"() <{value = 1 : index}> : () -> index
    %4 = "acc.getdeviceptr"(%arg0) <{dataClause = #acc<data_clause acc_getdeviceptr>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr) -> !llvm.ptr
    "acc.exit_data"(%4) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 1>}> : (!llvm.ptr) -> ()
    "acc.copyout"(%4, %arg0) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr, !llvm.ptr) -> ()
    %5 = "acc.getdeviceptr"(%arg0) <{dataClause = #acc<data_clause acc_getdeviceptr>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr) -> !llvm.ptr
    "acc.exit_data"(%5) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 1>}> : (!llvm.ptr) -> ()
    "acc.delete"(%5) <{dataClause = #acc<data_clause acc_delete>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (!llvm.ptr) -> ()
    %6 = "acc.getdeviceptr"(%arg0) <{dataClause = #acc<data_clause acc_getdeviceptr>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr) -> !llvm.ptr
    "acc.exit_data"(%6) <{async, finalize, operandSegmentSizes = array<i32: 0, 0, 0, 0, 1>}> : (!llvm.ptr) -> ()
    "acc.delete"(%6) <{dataClause = #acc<data_clause acc_delete>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (!llvm.ptr) -> ()
    %7 = "acc.getdeviceptr"(%arg0) <{dataClause = #acc<data_clause acc_getdeviceptr>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr) -> !llvm.ptr
    "acc.exit_data"(%7) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 1>}> : (!llvm.ptr) -> ()
    "acc.detach"(%7) <{dataClause = #acc<data_clause acc_detach>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (!llvm.ptr) -> ()
    %8 = "acc.getdeviceptr"(%arg0) <{dataClause = #acc<data_clause acc_getdeviceptr>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr) -> !llvm.ptr
    "acc.exit_data"(%8) <{async, operandSegmentSizes = array<i32: 0, 0, 0, 0, 1>}> : (!llvm.ptr) -> ()
    "acc.copyout"(%8, %arg0) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr, !llvm.ptr) -> ()
    %9 = "acc.getdeviceptr"(%arg0) <{dataClause = #acc<data_clause acc_getdeviceptr>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr) -> !llvm.ptr
    "acc.exit_data"(%9) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 1>, wait}> : (!llvm.ptr) -> ()
    "acc.delete"(%9) <{dataClause = #acc<data_clause acc_delete>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (!llvm.ptr) -> ()
    %10 = "acc.getdeviceptr"(%arg0) <{dataClause = #acc<data_clause acc_getdeviceptr>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr) -> !llvm.ptr
    "acc.exit_data"(%1, %10) <{operandSegmentSizes = array<i32: 0, 1, 0, 0, 1>}> : (i64, !llvm.ptr) -> ()
    "acc.copyout"(%10, %arg0) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr, !llvm.ptr) -> ()
    %11 = "acc.getdeviceptr"(%arg0) <{dataClause = #acc<data_clause acc_getdeviceptr>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr) -> !llvm.ptr
    "acc.exit_data"(%1, %11) <{operandSegmentSizes = array<i32: 0, 1, 0, 0, 1>}> : (i64, !llvm.ptr) -> ()
    "acc.copyout"(%11, %arg0) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr, !llvm.ptr) -> ()
    %12 = "acc.getdeviceptr"(%arg0) <{dataClause = #acc<data_clause acc_getdeviceptr>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr) -> !llvm.ptr
    "acc.exit_data"(%0, %12) <{operandSegmentSizes = array<i32: 1, 0, 0, 0, 1>}> : (i1, !llvm.ptr) -> ()
    "acc.copyout"(%12, %arg0) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr, !llvm.ptr) -> ()
    %13 = "acc.getdeviceptr"(%arg0) <{dataClause = #acc<data_clause acc_getdeviceptr>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr) -> !llvm.ptr
    "acc.exit_data"(%1, %2, %3, %13) <{operandSegmentSizes = array<i32: 0, 0, 1, 2, 1>}> : (i64, i32, index, !llvm.ptr) -> ()
    "acc.copyout"(%13, %arg0) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr, !llvm.ptr) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept detach_cover_0 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (!llvm.ptr) -> (), sym_name = "testexitdataop"}> ({
  ^bb0(%arg0: !llvm.ptr):
    %0 = "arith.constant"() <{value = true}> : () -> i1
    %1 = "arith.constant"() <{value = 1 : i64}> : () -> i64
    %2 = "arith.constant"() <{value = 1 : i32}> : () -> i32
    %3 = "arith.constant"() <{value = 1 : index}> : () -> index
    %4 = "acc.getdeviceptr"(%arg0) <{dataClause = #acc<data_clause acc_getdeviceptr>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr) -> !llvm.ptr
    "acc.exit_data"(%4) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 1>}> : (!llvm.ptr) -> ()
    "acc.copyout"(%4, %arg0) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr, !llvm.ptr) -> ()
    %5 = "acc.getdeviceptr"(%arg0) <{dataClause = #acc<data_clause acc_getdeviceptr>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr) -> !llvm.ptr
    "acc.exit_data"(%5) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 1>}> : (!llvm.ptr) -> ()
    "acc.delete"(%5) <{dataClause = #acc<data_clause acc_delete>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (!llvm.ptr) -> ()
    %6 = "acc.getdeviceptr"(%arg0) <{dataClause = #acc<data_clause acc_getdeviceptr>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr) -> !llvm.ptr
    "acc.exit_data"(%6) <{async, finalize, operandSegmentSizes = array<i32: 0, 0, 0, 0, 1>}> : (!llvm.ptr) -> ()
    "acc.delete"(%6) <{dataClause = #acc<data_clause acc_delete>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (!llvm.ptr) -> ()
    %7 = "acc.getdeviceptr"(%arg0) <{dataClause = #acc<data_clause acc_getdeviceptr>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr) -> !llvm.ptr
    "acc.exit_data"(%7) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 1>}> : (!llvm.ptr) -> ()
    "acc.detach"(%7) <{dataClause = #acc<data_clause acc_detach>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true, name = "x"}> : (!llvm.ptr) -> ()
    %8 = "acc.getdeviceptr"(%arg0) <{dataClause = #acc<data_clause acc_getdeviceptr>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr) -> !llvm.ptr
    "acc.exit_data"(%8) <{async, operandSegmentSizes = array<i32: 0, 0, 0, 0, 1>}> : (!llvm.ptr) -> ()
    "acc.copyout"(%8, %arg0) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr, !llvm.ptr) -> ()
    %9 = "acc.getdeviceptr"(%arg0) <{dataClause = #acc<data_clause acc_getdeviceptr>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr) -> !llvm.ptr
    "acc.exit_data"(%9) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 1>, wait}> : (!llvm.ptr) -> ()
    "acc.delete"(%9) <{dataClause = #acc<data_clause acc_delete>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (!llvm.ptr) -> ()
    %10 = "acc.getdeviceptr"(%arg0) <{dataClause = #acc<data_clause acc_getdeviceptr>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr) -> !llvm.ptr
    "acc.exit_data"(%1, %10) <{operandSegmentSizes = array<i32: 0, 1, 0, 0, 1>}> : (i64, !llvm.ptr) -> ()
    "acc.copyout"(%10, %arg0) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr, !llvm.ptr) -> ()
    %11 = "acc.getdeviceptr"(%arg0) <{dataClause = #acc<data_clause acc_getdeviceptr>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr) -> !llvm.ptr
    "acc.exit_data"(%1, %11) <{operandSegmentSizes = array<i32: 0, 1, 0, 0, 1>}> : (i64, !llvm.ptr) -> ()
    "acc.copyout"(%11, %arg0) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr, !llvm.ptr) -> ()
    %12 = "acc.getdeviceptr"(%arg0) <{dataClause = #acc<data_clause acc_getdeviceptr>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr) -> !llvm.ptr
    "acc.exit_data"(%0, %12) <{operandSegmentSizes = array<i32: 1, 0, 0, 0, 1>}> : (i1, !llvm.ptr) -> ()
    "acc.copyout"(%12, %arg0) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr, !llvm.ptr) -> ()
    %13 = "acc.getdeviceptr"(%arg0) <{dataClause = #acc<data_clause acc_getdeviceptr>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr) -> !llvm.ptr
    "acc.exit_data"(%1, %2, %3, %13) <{operandSegmentSizes = array<i32: 0, 0, 1, 2, 1>}> : (i64, i32, index, !llvm.ptr) -> ()
    "acc.copyout"(%13, %arg0) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr, !llvm.ptr) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @testexitdataop(%arg0: !llvm.ptr) {
    %true = arith.constant true
    %c1_i64 = arith.constant 1 : i64
    %c1_i32 = arith.constant 1 : i32
    %c1 = arith.constant 1 : index
    %0 = acc.getdeviceptr varPtr(%arg0 : !llvm.ptr) varType(f64) -> !llvm.ptr
    acc.exit_data dataOperands(%0 : !llvm.ptr)
    acc.copyout accPtr(%0 : !llvm.ptr) to varPtr(%arg0 : !llvm.ptr) varType(f64)
    %1 = acc.getdeviceptr varPtr(%arg0 : !llvm.ptr) varType(f64) -> !llvm.ptr
    acc.exit_data dataOperands(%1 : !llvm.ptr)
    acc.delete accPtr(%1 : !llvm.ptr)
    %2 = acc.getdeviceptr varPtr(%arg0 : !llvm.ptr) varType(f64) -> !llvm.ptr
    acc.exit_data async dataOperands(%2 : !llvm.ptr) attributes {finalize}
    acc.delete accPtr(%2 : !llvm.ptr)
    %3 = acc.getdeviceptr varPtr(%arg0 : !llvm.ptr) varType(f64) -> !llvm.ptr
    acc.exit_data dataOperands(%3 : !llvm.ptr)
    acc.detach accPtr(%3 : !llvm.ptr) {name = "x"}
    %4 = acc.getdeviceptr varPtr(%arg0 : !llvm.ptr) varType(f64) -> !llvm.ptr
    acc.exit_data async dataOperands(%4 : !llvm.ptr)
    acc.copyout accPtr(%4 : !llvm.ptr) to varPtr(%arg0 : !llvm.ptr) varType(f64)
    %5 = acc.getdeviceptr varPtr(%arg0 : !llvm.ptr) varType(f64) -> !llvm.ptr
    acc.exit_data wait dataOperands(%5 : !llvm.ptr)
    acc.delete accPtr(%5 : !llvm.ptr)
    %6 = acc.getdeviceptr varPtr(%arg0 : !llvm.ptr) varType(f64) -> !llvm.ptr
    acc.exit_data async(%c1_i64 : i64) dataOperands(%6 : !llvm.ptr)
    acc.copyout accPtr(%6 : !llvm.ptr) to varPtr(%arg0 : !llvm.ptr) varType(f64)
    %7 = acc.getdeviceptr varPtr(%arg0 : !llvm.ptr) varType(f64) -> !llvm.ptr
    acc.exit_data async(%c1_i64 : i64) dataOperands(%7 : !llvm.ptr)
    acc.copyout accPtr(%7 : !llvm.ptr) to varPtr(%arg0 : !llvm.ptr) varType(f64)
    %8 = acc.getdeviceptr varPtr(%arg0 : !llvm.ptr) varType(f64) -> !llvm.ptr
    acc.exit_data if(%true) dataOperands(%8 : !llvm.ptr)
    acc.copyout accPtr(%8 : !llvm.ptr) to varPtr(%arg0 : !llvm.ptr) varType(f64)
    %9 = acc.getdeviceptr varPtr(%arg0 : !llvm.ptr) varType(f64) -> !llvm.ptr
    acc.exit_data wait_devnum(%c1_i64 : i64) wait(%c1_i32, %c1 : i32, index) dataOperands(%9 : !llvm.ptr)
    acc.copyout accPtr(%9 : !llvm.ptr) to varPtr(%arg0 : !llvm.ptr) varType(f64)
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!llvm.ptr) -> (), sym_name = "testexitdataop"}> ({
  ^bb0(%arg0: !llvm.ptr):
    %0 = "arith.constant"() <{value = true}> : () -> i1
    %1 = "arith.constant"() <{value = 1 : i64}> : () -> i64
    %2 = "arith.constant"() <{value = 1 : i32}> : () -> i32
    %3 = "arith.constant"() <{value = 1 : index}> : () -> index
    %4 = "acc.getdeviceptr"(%arg0) <{dataClause = #acc<data_clause acc_getdeviceptr>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr) -> !llvm.ptr
    "acc.exit_data"(%4) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 1>}> : (!llvm.ptr) -> ()
    "acc.copyout"(%4, %arg0) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr, !llvm.ptr) -> ()
    %5 = "acc.getdeviceptr"(%arg0) <{dataClause = #acc<data_clause acc_getdeviceptr>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr) -> !llvm.ptr
    "acc.exit_data"(%5) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 1>}> : (!llvm.ptr) -> ()
    "acc.delete"(%5) <{dataClause = #acc<data_clause acc_delete>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (!llvm.ptr) -> ()
    %6 = "acc.getdeviceptr"(%arg0) <{dataClause = #acc<data_clause acc_getdeviceptr>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr) -> !llvm.ptr
    "acc.exit_data"(%6) <{async, finalize, operandSegmentSizes = array<i32: 0, 0, 0, 0, 1>}> : (!llvm.ptr) -> ()
    "acc.delete"(%6) <{dataClause = #acc<data_clause acc_delete>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (!llvm.ptr) -> ()
    %7 = "acc.getdeviceptr"(%arg0) <{dataClause = #acc<data_clause acc_getdeviceptr>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr) -> !llvm.ptr
    "acc.exit_data"(%7) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 1>}> : (!llvm.ptr) -> ()
    "acc.detach"(%7) <{dataClause = #acc<data_clause acc_detach>, implicit = false, modifiers = #acc<data_clause_modifier none>, name = "x", operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (!llvm.ptr) -> ()
    %8 = "acc.getdeviceptr"(%arg0) <{dataClause = #acc<data_clause acc_getdeviceptr>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr) -> !llvm.ptr
    "acc.exit_data"(%8) <{async, operandSegmentSizes = array<i32: 0, 0, 0, 0, 1>}> : (!llvm.ptr) -> ()
    "acc.copyout"(%8, %arg0) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr, !llvm.ptr) -> ()
    %9 = "acc.getdeviceptr"(%arg0) <{dataClause = #acc<data_clause acc_getdeviceptr>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr) -> !llvm.ptr
    "acc.exit_data"(%9) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 1>, wait}> : (!llvm.ptr) -> ()
    "acc.delete"(%9) <{dataClause = #acc<data_clause acc_delete>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (!llvm.ptr) -> ()
    %10 = "acc.getdeviceptr"(%arg0) <{dataClause = #acc<data_clause acc_getdeviceptr>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr) -> !llvm.ptr
    "acc.exit_data"(%1, %10) <{operandSegmentSizes = array<i32: 0, 1, 0, 0, 1>}> : (i64, !llvm.ptr) -> ()
    "acc.copyout"(%10, %arg0) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr, !llvm.ptr) -> ()
    %11 = "acc.getdeviceptr"(%arg0) <{dataClause = #acc<data_clause acc_getdeviceptr>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr) -> !llvm.ptr
    "acc.exit_data"(%1, %11) <{operandSegmentSizes = array<i32: 0, 1, 0, 0, 1>}> : (i64, !llvm.ptr) -> ()
    "acc.copyout"(%11, %arg0) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr, !llvm.ptr) -> ()
    %12 = "acc.getdeviceptr"(%arg0) <{dataClause = #acc<data_clause acc_getdeviceptr>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr) -> !llvm.ptr
    "acc.exit_data"(%0, %12) <{operandSegmentSizes = array<i32: 1, 0, 0, 0, 1>}> : (i1, !llvm.ptr) -> ()
    "acc.copyout"(%12, %arg0) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr, !llvm.ptr) -> ()
    %13 = "acc.getdeviceptr"(%arg0) <{dataClause = #acc<data_clause acc_getdeviceptr>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr) -> !llvm.ptr
    "acc.exit_data"(%1, %2, %3, %13) <{operandSegmentSizes = array<i32: 0, 0, 1, 2, 1>}> : (i64, i32, index, !llvm.ptr) -> ()
    "acc.copyout"(%13, %arg0) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr, !llvm.ptr) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify detach_cover_3 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (!llvm.ptr) -> (), sym_name = "testexitdataop"}> ({
  ^bb0(%arg0: !llvm.ptr):
    %0 = "arith.constant"() <{value = true}> : () -> i1
    %1 = "arith.constant"() <{value = 1 : i64}> : () -> i64
    %2 = "arith.constant"() <{value = 1 : i32}> : () -> i32
    %3 = "arith.constant"() <{value = 1 : index}> : () -> index
    %4 = "acc.getdeviceptr"(%arg0) <{dataClause = #acc<data_clause acc_getdeviceptr>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr) -> !llvm.ptr
    "acc.exit_data"(%4) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 1>}> : (!llvm.ptr) -> ()
    "acc.copyout"(%4, %arg0) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr, !llvm.ptr) -> ()
    %5 = "acc.getdeviceptr"(%arg0) <{dataClause = #acc<data_clause acc_getdeviceptr>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr) -> !llvm.ptr
    "acc.exit_data"(%5) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 1>}> : (!llvm.ptr) -> ()
    "acc.delete"(%5) <{dataClause = #acc<data_clause acc_delete>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (!llvm.ptr) -> ()
    %6 = "acc.getdeviceptr"(%arg0) <{dataClause = #acc<data_clause acc_getdeviceptr>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr) -> !llvm.ptr
    "acc.exit_data"(%6) <{async, finalize, operandSegmentSizes = array<i32: 0, 0, 0, 0, 1>}> : (!llvm.ptr) -> ()
    "acc.delete"(%6) <{dataClause = #acc<data_clause acc_delete>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (!llvm.ptr) -> ()
    %7 = "acc.getdeviceptr"(%arg0) <{dataClause = #acc<data_clause acc_getdeviceptr>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr) -> !llvm.ptr
    "acc.exit_data"(%7) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 1>}> : (!llvm.ptr) -> ()
    "acc.detach"(%7, %arg0) <{dataClause = #acc<data_clause acc_detach>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 1>, structured = true}> : (!llvm.ptr, !llvm.ptr) -> ()
    %8 = "acc.getdeviceptr"(%arg0) <{dataClause = #acc<data_clause acc_getdeviceptr>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr) -> !llvm.ptr
    "acc.exit_data"(%8) <{async, operandSegmentSizes = array<i32: 0, 0, 0, 0, 1>}> : (!llvm.ptr) -> ()
    "acc.copyout"(%8, %arg0) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr, !llvm.ptr) -> ()
    %9 = "acc.getdeviceptr"(%arg0) <{dataClause = #acc<data_clause acc_getdeviceptr>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr) -> !llvm.ptr
    "acc.exit_data"(%9) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 1>, wait}> : (!llvm.ptr) -> ()
    "acc.delete"(%9) <{dataClause = #acc<data_clause acc_delete>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (!llvm.ptr) -> ()
    %10 = "acc.getdeviceptr"(%arg0) <{dataClause = #acc<data_clause acc_getdeviceptr>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr) -> !llvm.ptr
    "acc.exit_data"(%1, %10) <{operandSegmentSizes = array<i32: 0, 1, 0, 0, 1>}> : (i64, !llvm.ptr) -> ()
    "acc.copyout"(%10, %arg0) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr, !llvm.ptr) -> ()
    %11 = "acc.getdeviceptr"(%arg0) <{dataClause = #acc<data_clause acc_getdeviceptr>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr) -> !llvm.ptr
    "acc.exit_data"(%1, %11) <{operandSegmentSizes = array<i32: 0, 1, 0, 0, 1>}> : (i64, !llvm.ptr) -> ()
    "acc.copyout"(%11, %arg0) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr, !llvm.ptr) -> ()
    %12 = "acc.getdeviceptr"(%arg0) <{dataClause = #acc<data_clause acc_getdeviceptr>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr) -> !llvm.ptr
    "acc.exit_data"(%0, %12) <{operandSegmentSizes = array<i32: 1, 0, 0, 0, 1>}> : (i1, !llvm.ptr) -> ()
    "acc.copyout"(%12, %arg0) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr, !llvm.ptr) -> ()
    %13 = "acc.getdeviceptr"(%arg0) <{dataClause = #acc<data_clause acc_getdeviceptr>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr) -> !llvm.ptr
    "acc.exit_data"(%1, %2, %3, %13) <{operandSegmentSizes = array<i32: 0, 0, 1, 2, 1>}> : (i64, i32, index, !llvm.ptr) -> ()
    "acc.copyout"(%13, %arg0) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr, !llvm.ptr) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'acc.detach' op operand #1 must be variadic of integer or index, but got '!llvm.ptr'"#,
        }
        reject_verify detach_cover_4 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (!llvm.ptr) -> (), sym_name = "testexitdataop"}> ({
  ^bb0(%arg0: !llvm.ptr):
    %0 = "arith.constant"() <{value = true}> : () -> i1
    %1 = "arith.constant"() <{value = 1 : i64}> : () -> i64
    %2 = "arith.constant"() <{value = 1 : i32}> : () -> i32
    %3 = "arith.constant"() <{value = 1 : index}> : () -> index
    %4 = "acc.getdeviceptr"(%arg0) <{dataClause = #acc<data_clause acc_getdeviceptr>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr) -> !llvm.ptr
    "acc.exit_data"(%4) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 1>}> : (!llvm.ptr) -> ()
    "acc.copyout"(%4, %arg0) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr, !llvm.ptr) -> ()
    %5 = "acc.getdeviceptr"(%arg0) <{dataClause = #acc<data_clause acc_getdeviceptr>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr) -> !llvm.ptr
    "acc.exit_data"(%5) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 1>}> : (!llvm.ptr) -> ()
    "acc.delete"(%5) <{dataClause = #acc<data_clause acc_delete>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (!llvm.ptr) -> ()
    %6 = "acc.getdeviceptr"(%arg0) <{dataClause = #acc<data_clause acc_getdeviceptr>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr) -> !llvm.ptr
    "acc.exit_data"(%6) <{async, finalize, operandSegmentSizes = array<i32: 0, 0, 0, 0, 1>}> : (!llvm.ptr) -> ()
    "acc.delete"(%6) <{dataClause = #acc<data_clause acc_delete>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (!llvm.ptr) -> ()
    %7 = "acc.getdeviceptr"(%arg0) <{dataClause = #acc<data_clause acc_getdeviceptr>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr) -> !llvm.ptr
    "acc.exit_data"(%7) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 1>}> : (!llvm.ptr) -> ()
    "acc.detach"(%7, %arg0) <{dataClause = #acc<data_clause acc_detach>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0>, structured = true}> : (!llvm.ptr, !llvm.ptr) -> ()
    %8 = "acc.getdeviceptr"(%arg0) <{dataClause = #acc<data_clause acc_getdeviceptr>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr) -> !llvm.ptr
    "acc.exit_data"(%8) <{async, operandSegmentSizes = array<i32: 0, 0, 0, 0, 1>}> : (!llvm.ptr) -> ()
    "acc.copyout"(%8, %arg0) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr, !llvm.ptr) -> ()
    %9 = "acc.getdeviceptr"(%arg0) <{dataClause = #acc<data_clause acc_getdeviceptr>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr) -> !llvm.ptr
    "acc.exit_data"(%9) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 1>, wait}> : (!llvm.ptr) -> ()
    "acc.delete"(%9) <{dataClause = #acc<data_clause acc_delete>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (!llvm.ptr) -> ()
    %10 = "acc.getdeviceptr"(%arg0) <{dataClause = #acc<data_clause acc_getdeviceptr>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr) -> !llvm.ptr
    "acc.exit_data"(%1, %10) <{operandSegmentSizes = array<i32: 0, 1, 0, 0, 1>}> : (i64, !llvm.ptr) -> ()
    "acc.copyout"(%10, %arg0) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr, !llvm.ptr) -> ()
    %11 = "acc.getdeviceptr"(%arg0) <{dataClause = #acc<data_clause acc_getdeviceptr>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr) -> !llvm.ptr
    "acc.exit_data"(%1, %11) <{operandSegmentSizes = array<i32: 0, 1, 0, 0, 1>}> : (i64, !llvm.ptr) -> ()
    "acc.copyout"(%11, %arg0) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr, !llvm.ptr) -> ()
    %12 = "acc.getdeviceptr"(%arg0) <{dataClause = #acc<data_clause acc_getdeviceptr>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr) -> !llvm.ptr
    "acc.exit_data"(%0, %12) <{operandSegmentSizes = array<i32: 1, 0, 0, 0, 1>}> : (i1, !llvm.ptr) -> ()
    "acc.copyout"(%12, %arg0) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr, !llvm.ptr) -> ()
    %13 = "acc.getdeviceptr"(%arg0) <{dataClause = #acc<data_clause acc_getdeviceptr>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr) -> !llvm.ptr
    "acc.exit_data"(%1, %2, %3, %13) <{operandSegmentSizes = array<i32: 0, 0, 1, 2, 1>}> : (i64, i32, index, !llvm.ptr) -> ()
    "acc.copyout"(%13, %arg0) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr, !llvm.ptr) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'acc.detach' op operand #1 must be variadic of Type for representing acc data clause bounds information, but got '!llvm.ptr'"#,
        }
        accept detach_cover_1 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (!llvm.ptr) -> (), sym_name = "testexitdataop"}> ({
  ^bb0(%arg0: !llvm.ptr):
    %0 = "arith.constant"() <{value = true}> : () -> i1
    %1 = "arith.constant"() <{value = 1 : i64}> : () -> i64
    %2 = "arith.constant"() <{value = 1 : i32}> : () -> i32
    %3 = "arith.constant"() <{value = 1 : index}> : () -> index
    %4 = "acc.getdeviceptr"(%arg0) <{dataClause = #acc<data_clause acc_getdeviceptr>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr) -> !llvm.ptr
    "acc.exit_data"(%4) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 1>}> : (!llvm.ptr) -> ()
    "acc.copyout"(%4, %arg0) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr, !llvm.ptr) -> ()
    %5 = "acc.getdeviceptr"(%arg0) <{dataClause = #acc<data_clause acc_getdeviceptr>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr) -> !llvm.ptr
    "acc.exit_data"(%5) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 1>}> : (!llvm.ptr) -> ()
    "acc.delete"(%5) <{dataClause = #acc<data_clause acc_delete>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (!llvm.ptr) -> ()
    %6 = "acc.getdeviceptr"(%arg0) <{dataClause = #acc<data_clause acc_getdeviceptr>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr) -> !llvm.ptr
    "acc.exit_data"(%6) <{async, finalize, operandSegmentSizes = array<i32: 0, 0, 0, 0, 1>}> : (!llvm.ptr) -> ()
    "acc.delete"(%6) <{dataClause = #acc<data_clause acc_delete>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (!llvm.ptr) -> ()
    %7 = "acc.getdeviceptr"(%arg0) <{dataClause = #acc<data_clause acc_getdeviceptr>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr) -> !llvm.ptr
    "acc.exit_data"(%7) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 1>}> : (!llvm.ptr) -> ()
    "acc.detach"(%7) <{dataClause = #acc<data_clause acc_detach>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true, asyncOnly = []}> : (!llvm.ptr) -> ()
    %8 = "acc.getdeviceptr"(%arg0) <{dataClause = #acc<data_clause acc_getdeviceptr>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr) -> !llvm.ptr
    "acc.exit_data"(%8) <{async, operandSegmentSizes = array<i32: 0, 0, 0, 0, 1>}> : (!llvm.ptr) -> ()
    "acc.copyout"(%8, %arg0) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr, !llvm.ptr) -> ()
    %9 = "acc.getdeviceptr"(%arg0) <{dataClause = #acc<data_clause acc_getdeviceptr>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr) -> !llvm.ptr
    "acc.exit_data"(%9) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 1>, wait}> : (!llvm.ptr) -> ()
    "acc.delete"(%9) <{dataClause = #acc<data_clause acc_delete>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (!llvm.ptr) -> ()
    %10 = "acc.getdeviceptr"(%arg0) <{dataClause = #acc<data_clause acc_getdeviceptr>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr) -> !llvm.ptr
    "acc.exit_data"(%1, %10) <{operandSegmentSizes = array<i32: 0, 1, 0, 0, 1>}> : (i64, !llvm.ptr) -> ()
    "acc.copyout"(%10, %arg0) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr, !llvm.ptr) -> ()
    %11 = "acc.getdeviceptr"(%arg0) <{dataClause = #acc<data_clause acc_getdeviceptr>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr) -> !llvm.ptr
    "acc.exit_data"(%1, %11) <{operandSegmentSizes = array<i32: 0, 1, 0, 0, 1>}> : (i64, !llvm.ptr) -> ()
    "acc.copyout"(%11, %arg0) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr, !llvm.ptr) -> ()
    %12 = "acc.getdeviceptr"(%arg0) <{dataClause = #acc<data_clause acc_getdeviceptr>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr) -> !llvm.ptr
    "acc.exit_data"(%0, %12) <{operandSegmentSizes = array<i32: 1, 0, 0, 0, 1>}> : (i1, !llvm.ptr) -> ()
    "acc.copyout"(%12, %arg0) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr, !llvm.ptr) -> ()
    %13 = "acc.getdeviceptr"(%arg0) <{dataClause = #acc<data_clause acc_getdeviceptr>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr) -> !llvm.ptr
    "acc.exit_data"(%1, %2, %3, %13) <{operandSegmentSizes = array<i32: 0, 0, 1, 2, 1>}> : (i64, i32, index, !llvm.ptr) -> ()
    "acc.copyout"(%13, %arg0) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr, !llvm.ptr) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @testexitdataop(%arg0: !llvm.ptr) {
    %true = arith.constant true
    %c1_i64 = arith.constant 1 : i64
    %c1_i32 = arith.constant 1 : i32
    %c1 = arith.constant 1 : index
    %0 = acc.getdeviceptr varPtr(%arg0 : !llvm.ptr) varType(f64) -> !llvm.ptr
    acc.exit_data dataOperands(%0 : !llvm.ptr)
    acc.copyout accPtr(%0 : !llvm.ptr) to varPtr(%arg0 : !llvm.ptr) varType(f64)
    %1 = acc.getdeviceptr varPtr(%arg0 : !llvm.ptr) varType(f64) -> !llvm.ptr
    acc.exit_data dataOperands(%1 : !llvm.ptr)
    acc.delete accPtr(%1 : !llvm.ptr)
    %2 = acc.getdeviceptr varPtr(%arg0 : !llvm.ptr) varType(f64) -> !llvm.ptr
    acc.exit_data async dataOperands(%2 : !llvm.ptr) attributes {finalize}
    acc.delete accPtr(%2 : !llvm.ptr)
    %3 = acc.getdeviceptr varPtr(%arg0 : !llvm.ptr) varType(f64) -> !llvm.ptr
    acc.exit_data dataOperands(%3 : !llvm.ptr)
    acc.detach accPtr(%3 : !llvm.ptr) async()
    %4 = acc.getdeviceptr varPtr(%arg0 : !llvm.ptr) varType(f64) -> !llvm.ptr
    acc.exit_data async dataOperands(%4 : !llvm.ptr)
    acc.copyout accPtr(%4 : !llvm.ptr) to varPtr(%arg0 : !llvm.ptr) varType(f64)
    %5 = acc.getdeviceptr varPtr(%arg0 : !llvm.ptr) varType(f64) -> !llvm.ptr
    acc.exit_data wait dataOperands(%5 : !llvm.ptr)
    acc.delete accPtr(%5 : !llvm.ptr)
    %6 = acc.getdeviceptr varPtr(%arg0 : !llvm.ptr) varType(f64) -> !llvm.ptr
    acc.exit_data async(%c1_i64 : i64) dataOperands(%6 : !llvm.ptr)
    acc.copyout accPtr(%6 : !llvm.ptr) to varPtr(%arg0 : !llvm.ptr) varType(f64)
    %7 = acc.getdeviceptr varPtr(%arg0 : !llvm.ptr) varType(f64) -> !llvm.ptr
    acc.exit_data async(%c1_i64 : i64) dataOperands(%7 : !llvm.ptr)
    acc.copyout accPtr(%7 : !llvm.ptr) to varPtr(%arg0 : !llvm.ptr) varType(f64)
    %8 = acc.getdeviceptr varPtr(%arg0 : !llvm.ptr) varType(f64) -> !llvm.ptr
    acc.exit_data if(%true) dataOperands(%8 : !llvm.ptr)
    acc.copyout accPtr(%8 : !llvm.ptr) to varPtr(%arg0 : !llvm.ptr) varType(f64)
    %9 = acc.getdeviceptr varPtr(%arg0 : !llvm.ptr) varType(f64) -> !llvm.ptr
    acc.exit_data wait_devnum(%c1_i64 : i64) wait(%c1_i32, %c1 : i32, index) dataOperands(%9 : !llvm.ptr)
    acc.copyout accPtr(%9 : !llvm.ptr) to varPtr(%arg0 : !llvm.ptr) varType(f64)
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!llvm.ptr) -> (), sym_name = "testexitdataop"}> ({
  ^bb0(%arg0: !llvm.ptr):
    %0 = "arith.constant"() <{value = true}> : () -> i1
    %1 = "arith.constant"() <{value = 1 : i64}> : () -> i64
    %2 = "arith.constant"() <{value = 1 : i32}> : () -> i32
    %3 = "arith.constant"() <{value = 1 : index}> : () -> index
    %4 = "acc.getdeviceptr"(%arg0) <{dataClause = #acc<data_clause acc_getdeviceptr>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr) -> !llvm.ptr
    "acc.exit_data"(%4) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 1>}> : (!llvm.ptr) -> ()
    "acc.copyout"(%4, %arg0) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr, !llvm.ptr) -> ()
    %5 = "acc.getdeviceptr"(%arg0) <{dataClause = #acc<data_clause acc_getdeviceptr>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr) -> !llvm.ptr
    "acc.exit_data"(%5) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 1>}> : (!llvm.ptr) -> ()
    "acc.delete"(%5) <{dataClause = #acc<data_clause acc_delete>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (!llvm.ptr) -> ()
    %6 = "acc.getdeviceptr"(%arg0) <{dataClause = #acc<data_clause acc_getdeviceptr>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr) -> !llvm.ptr
    "acc.exit_data"(%6) <{async, finalize, operandSegmentSizes = array<i32: 0, 0, 0, 0, 1>}> : (!llvm.ptr) -> ()
    "acc.delete"(%6) <{dataClause = #acc<data_clause acc_delete>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (!llvm.ptr) -> ()
    %7 = "acc.getdeviceptr"(%arg0) <{dataClause = #acc<data_clause acc_getdeviceptr>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr) -> !llvm.ptr
    "acc.exit_data"(%7) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 1>}> : (!llvm.ptr) -> ()
    "acc.detach"(%7) <{asyncOnly = [], dataClause = #acc<data_clause acc_detach>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (!llvm.ptr) -> ()
    %8 = "acc.getdeviceptr"(%arg0) <{dataClause = #acc<data_clause acc_getdeviceptr>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr) -> !llvm.ptr
    "acc.exit_data"(%8) <{async, operandSegmentSizes = array<i32: 0, 0, 0, 0, 1>}> : (!llvm.ptr) -> ()
    "acc.copyout"(%8, %arg0) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr, !llvm.ptr) -> ()
    %9 = "acc.getdeviceptr"(%arg0) <{dataClause = #acc<data_clause acc_getdeviceptr>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr) -> !llvm.ptr
    "acc.exit_data"(%9) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 1>, wait}> : (!llvm.ptr) -> ()
    "acc.delete"(%9) <{dataClause = #acc<data_clause acc_delete>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (!llvm.ptr) -> ()
    %10 = "acc.getdeviceptr"(%arg0) <{dataClause = #acc<data_clause acc_getdeviceptr>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr) -> !llvm.ptr
    "acc.exit_data"(%1, %10) <{operandSegmentSizes = array<i32: 0, 1, 0, 0, 1>}> : (i64, !llvm.ptr) -> ()
    "acc.copyout"(%10, %arg0) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr, !llvm.ptr) -> ()
    %11 = "acc.getdeviceptr"(%arg0) <{dataClause = #acc<data_clause acc_getdeviceptr>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr) -> !llvm.ptr
    "acc.exit_data"(%1, %11) <{operandSegmentSizes = array<i32: 0, 1, 0, 0, 1>}> : (i64, !llvm.ptr) -> ()
    "acc.copyout"(%11, %arg0) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr, !llvm.ptr) -> ()
    %12 = "acc.getdeviceptr"(%arg0) <{dataClause = #acc<data_clause acc_getdeviceptr>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr) -> !llvm.ptr
    "acc.exit_data"(%0, %12) <{operandSegmentSizes = array<i32: 1, 0, 0, 0, 1>}> : (i1, !llvm.ptr) -> ()
    "acc.copyout"(%12, %arg0) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr, !llvm.ptr) -> ()
    %13 = "acc.getdeviceptr"(%arg0) <{dataClause = #acc<data_clause acc_getdeviceptr>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr) -> !llvm.ptr
    "acc.exit_data"(%1, %2, %3, %13) <{operandSegmentSizes = array<i32: 0, 0, 1, 2, 1>}> : (i64, i32, index, !llvm.ptr) -> ()
    "acc.copyout"(%13, %arg0) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr, !llvm.ptr) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept detach_cover_2 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (!llvm.ptr) -> (), sym_name = "testexitdataop"}> ({
  ^bb0(%arg0: !llvm.ptr):
    %0 = "arith.constant"() <{value = true}> : () -> i1
    %1 = "arith.constant"() <{value = 1 : i64}> : () -> i64
    %2 = "arith.constant"() <{value = 1 : i32}> : () -> i32
    %3 = "arith.constant"() <{value = 1 : index}> : () -> index
    %4 = "acc.getdeviceptr"(%arg0) <{dataClause = #acc<data_clause acc_getdeviceptr>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr) -> !llvm.ptr
    "acc.exit_data"(%4) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 1>}> : (!llvm.ptr) -> ()
    "acc.copyout"(%4, %arg0) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr, !llvm.ptr) -> ()
    %5 = "acc.getdeviceptr"(%arg0) <{dataClause = #acc<data_clause acc_getdeviceptr>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr) -> !llvm.ptr
    "acc.exit_data"(%5) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 1>}> : (!llvm.ptr) -> ()
    "acc.delete"(%5) <{dataClause = #acc<data_clause acc_delete>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (!llvm.ptr) -> ()
    %6 = "acc.getdeviceptr"(%arg0) <{dataClause = #acc<data_clause acc_getdeviceptr>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr) -> !llvm.ptr
    "acc.exit_data"(%6) <{async, finalize, operandSegmentSizes = array<i32: 0, 0, 0, 0, 1>}> : (!llvm.ptr) -> ()
    "acc.delete"(%6) <{dataClause = #acc<data_clause acc_delete>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (!llvm.ptr) -> ()
    %7 = "acc.getdeviceptr"(%arg0) <{dataClause = #acc<data_clause acc_getdeviceptr>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr) -> !llvm.ptr
    "acc.exit_data"(%7) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 1>}> : (!llvm.ptr) -> ()
    "acc.detach"(%7) <{dataClause = #acc<data_clause acc_detach>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true, asyncOperandsDeviceType = []}> : (!llvm.ptr) -> ()
    %8 = "acc.getdeviceptr"(%arg0) <{dataClause = #acc<data_clause acc_getdeviceptr>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr) -> !llvm.ptr
    "acc.exit_data"(%8) <{async, operandSegmentSizes = array<i32: 0, 0, 0, 0, 1>}> : (!llvm.ptr) -> ()
    "acc.copyout"(%8, %arg0) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr, !llvm.ptr) -> ()
    %9 = "acc.getdeviceptr"(%arg0) <{dataClause = #acc<data_clause acc_getdeviceptr>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr) -> !llvm.ptr
    "acc.exit_data"(%9) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 1>, wait}> : (!llvm.ptr) -> ()
    "acc.delete"(%9) <{dataClause = #acc<data_clause acc_delete>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (!llvm.ptr) -> ()
    %10 = "acc.getdeviceptr"(%arg0) <{dataClause = #acc<data_clause acc_getdeviceptr>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr) -> !llvm.ptr
    "acc.exit_data"(%1, %10) <{operandSegmentSizes = array<i32: 0, 1, 0, 0, 1>}> : (i64, !llvm.ptr) -> ()
    "acc.copyout"(%10, %arg0) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr, !llvm.ptr) -> ()
    %11 = "acc.getdeviceptr"(%arg0) <{dataClause = #acc<data_clause acc_getdeviceptr>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr) -> !llvm.ptr
    "acc.exit_data"(%1, %11) <{operandSegmentSizes = array<i32: 0, 1, 0, 0, 1>}> : (i64, !llvm.ptr) -> ()
    "acc.copyout"(%11, %arg0) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr, !llvm.ptr) -> ()
    %12 = "acc.getdeviceptr"(%arg0) <{dataClause = #acc<data_clause acc_getdeviceptr>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr) -> !llvm.ptr
    "acc.exit_data"(%0, %12) <{operandSegmentSizes = array<i32: 1, 0, 0, 0, 1>}> : (i1, !llvm.ptr) -> ()
    "acc.copyout"(%12, %arg0) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr, !llvm.ptr) -> ()
    %13 = "acc.getdeviceptr"(%arg0) <{dataClause = #acc<data_clause acc_getdeviceptr>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr) -> !llvm.ptr
    "acc.exit_data"(%1, %2, %3, %13) <{operandSegmentSizes = array<i32: 0, 0, 1, 2, 1>}> : (i64, i32, index, !llvm.ptr) -> ()
    "acc.copyout"(%13, %arg0) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr, !llvm.ptr) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @testexitdataop(%arg0: !llvm.ptr) {
    %true = arith.constant true
    %c1_i64 = arith.constant 1 : i64
    %c1_i32 = arith.constant 1 : i32
    %c1 = arith.constant 1 : index
    %0 = acc.getdeviceptr varPtr(%arg0 : !llvm.ptr) varType(f64) -> !llvm.ptr
    acc.exit_data dataOperands(%0 : !llvm.ptr)
    acc.copyout accPtr(%0 : !llvm.ptr) to varPtr(%arg0 : !llvm.ptr) varType(f64)
    %1 = acc.getdeviceptr varPtr(%arg0 : !llvm.ptr) varType(f64) -> !llvm.ptr
    acc.exit_data dataOperands(%1 : !llvm.ptr)
    acc.delete accPtr(%1 : !llvm.ptr)
    %2 = acc.getdeviceptr varPtr(%arg0 : !llvm.ptr) varType(f64) -> !llvm.ptr
    acc.exit_data async dataOperands(%2 : !llvm.ptr) attributes {finalize}
    acc.delete accPtr(%2 : !llvm.ptr)
    %3 = acc.getdeviceptr varPtr(%arg0 : !llvm.ptr) varType(f64) -> !llvm.ptr
    acc.exit_data dataOperands(%3 : !llvm.ptr)
    acc.detach accPtr(%3 : !llvm.ptr) async()
    %4 = acc.getdeviceptr varPtr(%arg0 : !llvm.ptr) varType(f64) -> !llvm.ptr
    acc.exit_data async dataOperands(%4 : !llvm.ptr)
    acc.copyout accPtr(%4 : !llvm.ptr) to varPtr(%arg0 : !llvm.ptr) varType(f64)
    %5 = acc.getdeviceptr varPtr(%arg0 : !llvm.ptr) varType(f64) -> !llvm.ptr
    acc.exit_data wait dataOperands(%5 : !llvm.ptr)
    acc.delete accPtr(%5 : !llvm.ptr)
    %6 = acc.getdeviceptr varPtr(%arg0 : !llvm.ptr) varType(f64) -> !llvm.ptr
    acc.exit_data async(%c1_i64 : i64) dataOperands(%6 : !llvm.ptr)
    acc.copyout accPtr(%6 : !llvm.ptr) to varPtr(%arg0 : !llvm.ptr) varType(f64)
    %7 = acc.getdeviceptr varPtr(%arg0 : !llvm.ptr) varType(f64) -> !llvm.ptr
    acc.exit_data async(%c1_i64 : i64) dataOperands(%7 : !llvm.ptr)
    acc.copyout accPtr(%7 : !llvm.ptr) to varPtr(%arg0 : !llvm.ptr) varType(f64)
    %8 = acc.getdeviceptr varPtr(%arg0 : !llvm.ptr) varType(f64) -> !llvm.ptr
    acc.exit_data if(%true) dataOperands(%8 : !llvm.ptr)
    acc.copyout accPtr(%8 : !llvm.ptr) to varPtr(%arg0 : !llvm.ptr) varType(f64)
    %9 = acc.getdeviceptr varPtr(%arg0 : !llvm.ptr) varType(f64) -> !llvm.ptr
    acc.exit_data wait_devnum(%c1_i64 : i64) wait(%c1_i32, %c1 : i32, index) dataOperands(%9 : !llvm.ptr)
    acc.copyout accPtr(%9 : !llvm.ptr) to varPtr(%arg0 : !llvm.ptr) varType(f64)
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!llvm.ptr) -> (), sym_name = "testexitdataop"}> ({
  ^bb0(%arg0: !llvm.ptr):
    %0 = "arith.constant"() <{value = true}> : () -> i1
    %1 = "arith.constant"() <{value = 1 : i64}> : () -> i64
    %2 = "arith.constant"() <{value = 1 : i32}> : () -> i32
    %3 = "arith.constant"() <{value = 1 : index}> : () -> index
    %4 = "acc.getdeviceptr"(%arg0) <{dataClause = #acc<data_clause acc_getdeviceptr>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr) -> !llvm.ptr
    "acc.exit_data"(%4) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 1>}> : (!llvm.ptr) -> ()
    "acc.copyout"(%4, %arg0) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr, !llvm.ptr) -> ()
    %5 = "acc.getdeviceptr"(%arg0) <{dataClause = #acc<data_clause acc_getdeviceptr>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr) -> !llvm.ptr
    "acc.exit_data"(%5) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 1>}> : (!llvm.ptr) -> ()
    "acc.delete"(%5) <{dataClause = #acc<data_clause acc_delete>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (!llvm.ptr) -> ()
    %6 = "acc.getdeviceptr"(%arg0) <{dataClause = #acc<data_clause acc_getdeviceptr>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr) -> !llvm.ptr
    "acc.exit_data"(%6) <{async, finalize, operandSegmentSizes = array<i32: 0, 0, 0, 0, 1>}> : (!llvm.ptr) -> ()
    "acc.delete"(%6) <{dataClause = #acc<data_clause acc_delete>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (!llvm.ptr) -> ()
    %7 = "acc.getdeviceptr"(%arg0) <{dataClause = #acc<data_clause acc_getdeviceptr>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr) -> !llvm.ptr
    "acc.exit_data"(%7) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 1>}> : (!llvm.ptr) -> ()
    "acc.detach"(%7) <{asyncOperandsDeviceType = [], dataClause = #acc<data_clause acc_detach>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (!llvm.ptr) -> ()
    %8 = "acc.getdeviceptr"(%arg0) <{dataClause = #acc<data_clause acc_getdeviceptr>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr) -> !llvm.ptr
    "acc.exit_data"(%8) <{async, operandSegmentSizes = array<i32: 0, 0, 0, 0, 1>}> : (!llvm.ptr) -> ()
    "acc.copyout"(%8, %arg0) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr, !llvm.ptr) -> ()
    %9 = "acc.getdeviceptr"(%arg0) <{dataClause = #acc<data_clause acc_getdeviceptr>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr) -> !llvm.ptr
    "acc.exit_data"(%9) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 1>, wait}> : (!llvm.ptr) -> ()
    "acc.delete"(%9) <{dataClause = #acc<data_clause acc_delete>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (!llvm.ptr) -> ()
    %10 = "acc.getdeviceptr"(%arg0) <{dataClause = #acc<data_clause acc_getdeviceptr>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr) -> !llvm.ptr
    "acc.exit_data"(%1, %10) <{operandSegmentSizes = array<i32: 0, 1, 0, 0, 1>}> : (i64, !llvm.ptr) -> ()
    "acc.copyout"(%10, %arg0) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr, !llvm.ptr) -> ()
    %11 = "acc.getdeviceptr"(%arg0) <{dataClause = #acc<data_clause acc_getdeviceptr>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr) -> !llvm.ptr
    "acc.exit_data"(%1, %11) <{operandSegmentSizes = array<i32: 0, 1, 0, 0, 1>}> : (i64, !llvm.ptr) -> ()
    "acc.copyout"(%11, %arg0) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr, !llvm.ptr) -> ()
    %12 = "acc.getdeviceptr"(%arg0) <{dataClause = #acc<data_clause acc_getdeviceptr>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr) -> !llvm.ptr
    "acc.exit_data"(%0, %12) <{operandSegmentSizes = array<i32: 1, 0, 0, 0, 1>}> : (i1, !llvm.ptr) -> ()
    "acc.copyout"(%12, %arg0) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr, !llvm.ptr) -> ()
    %13 = "acc.getdeviceptr"(%arg0) <{dataClause = #acc<data_clause acc_getdeviceptr>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr) -> !llvm.ptr
    "acc.exit_data"(%1, %2, %3, %13) <{operandSegmentSizes = array<i32: 0, 0, 1, 2, 1>}> : (i64, i32, index, !llvm.ptr) -> ()
    "acc.copyout"(%13, %arg0) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr, !llvm.ptr) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
