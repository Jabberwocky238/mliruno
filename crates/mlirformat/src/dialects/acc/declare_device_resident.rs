#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `acc.declare_device_resident`: Represents acc declare device_resident semantics.
///
/// Description of arguments:
/// - `var`: The variable to copy. Must be either `MappableType` or
/// `PointerLikeType`.
/// - `varType`: The type of the variable that is being copied. When `var` is
/// a `MappableType`, this matches the type of `var`. When `var` is a
/// `PointerLikeType`, this type holds information about the target of the
/// pointer.
/// - `varPtrPtr`: Specifies the address of the address of `var` - only used
/// when the variable copied is a field in a struct. This is important for
/// OpenACC due to implicit attach semantics on data clauses (2.6.4).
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
/// - `modifiers`: Keeps track of the data clause modifiers (eg zero, readonly, etc)
/// - `name`: Holds the name of variable as specified in user clause (including bounds).
///
/// The async values attached to the data entry operation imply that the data
/// action applies to all device types specified by the device_type clauses
/// using the activity queues on these devices as defined by the async values.
#[mlir::op(
    "acc.declare_device_resident",
    format = "custom<Var>($var) `:` custom<VarPtrType>(type($var), $varType) oilist(`varPtrPtr` `(` $varPtrPtr `:` type($varPtrPtr) `)` | `bounds` `(` $bounds `)` | `async` `` custom<DeviceTypeOperandsWithKeywordOnly>($asyncOperands, type($asyncOperands), $asyncOperandsDeviceType, $asyncOnly) | `recipe` `(` custom<RecipeSym>($recipe) `)`) `->` type($accVar) attr-dict",
    results(acc_var),
    traits(AttrSizedOperandSegments),
    effects(custom),
    ods(
        "varType" = C::Type(None),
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
        "name" = C::Str,
        "recipe" = C::SymbolRef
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
pub struct DeclareDeviceResidentOp<'a> {
    #[slot(var_ty)]
    pub var: ValueId,
    #[slot(var_ptr_ptr_ty, name = "varPtrPtr")]
    pub var_ptr_ptr: Vec<ValueId>,
    #[slot(bounds_ty)]
    pub bounds: Vec<ValueId>,
    #[slot(async_operands_ty, name = "asyncOperands")]
    pub async_operands: Vec<ValueId>,
    #[attr(name = "varType")]
    pub var_type: Attribute<'a>,
    #[attr(name = "asyncOperandsDeviceType")]
    pub async_operands_device_type: Option<Attribute<'a>>,
    #[attr(name = "asyncOnly")]
    pub async_only: Option<Attribute<'a>>,
    #[attr(name = "dataClause", dialect = "acc<data_clause", default = "acc_declare_device_resident")]
    pub data_clause: Option<Attribute<'a>>,
    #[attr(default = "true")]
    pub structured: Option<Attribute<'a>>,
    #[attr(default = "false")]
    pub implicit: Option<Attribute<'a>>,
    #[attr(dialect = "acc<data_clause_modifier", default = "none")]
    pub modifiers: Option<Attribute<'a>>,
    pub name: Option<Attribute<'a>>,
    pub recipe: Option<Attribute<'a>>,
    pub var_ty: Type<'a>,
    pub var_ptr_ptr_ty: Vec<Type<'a>>,
    #[dtype(is = "!acc.data_bounds_ty")]
    pub bounds_ty: Type<'a>,
    pub async_operands_ty: Vec<Type<'a>>,
    #[dtype(name = "accVar")]
    pub acc_var: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept declare_device_resident_upstream {
            input: r#"func.func @testdeclareop(%a: memref<f32>, %b: memref<f32>, %c: memref<f32>) -> () {
  %0 = acc.copyin varPtr(%a : memref<f32>) -> memref<f32>
  // copyin(zero)
  %1 = acc.copyin varPtr(%b : memref<f32>) -> memref<f32> {dataClause = #acc<data_clause acc_copyin_readonly>}
  // copy
  %2 = acc.copyin varPtr(%c : memref<f32>) -> memref<f32> {dataClause = #acc<data_clause acc_copy>}
  acc.declare_enter dataOperands(%0, %1, %2 : memref<f32>, memref<f32>, memref<f32>)

  %3 = acc.create varPtr(%a : memref<f32>) -> memref<f32>
  // copyout
  %4 = acc.create varPtr(%b : memref<f32>) -> memref<f32> {dataClause = #acc<data_clause acc_copyout>}
  %5 = acc.present varPtr(%c : memref<f32>) -> memref<f32>
  acc.declare_enter dataOperands(%3, %4, %5 : memref<f32>, memref<f32>, memref<f32>)

  %6 = acc.deviceptr varPtr(%a : memref<f32>) -> memref<f32>
  %7 = acc.declare_device_resident varPtr(%b : memref<f32>) -> memref<f32>
  %8 = acc.declare_link varPtr(%c : memref<f32>) -> memref<f32>
  acc.declare_enter dataOperands(%6, %7, %8 : memref<f32>, memref<f32>, memref<f32>)

  acc.declare_exit dataOperands(%7, %8 : memref<f32>, memref<f32>)
  acc.delete accPtr(%7 : memref<f32>) {dataClause = #acc<data_clause acc_declare_device_resident> }
  acc.delete accPtr(%8 : memref<f32>) {dataClause = #acc<data_clause acc_declare_link> }

  acc.declare_exit dataOperands(%3, %4, %5 : memref<f32>, memref<f32>, memref<f32>)
  acc.delete accPtr(%3 : memref<f32>) {dataClause = #acc<data_clause acc_create> }
  acc.copyout accPtr(%4 : memref<f32>) to varPtr(%b : memref<f32>)
  acc.delete accPtr(%5 : memref<f32>) {dataClause = #acc<data_clause acc_present> }

  acc.declare_exit dataOperands(%0, %1, %2 : memref<f32>, memref<f32>, memref<f32>)
  acc.delete accPtr(%0 : memref<f32>) {dataClause = #acc<data_clause acc_copyin> }
  acc.delete accPtr(%1 : memref<f32>) {dataClause = #acc<data_clause acc_copyin_readonly> }
  acc.copyout accPtr(%2 : memref<f32>) to varPtr(%c : memref<f32>) { dataClause = #acc<data_clause acc_copy> }

  return
}
"#,
            custom: r#"module {
  func.func @testdeclareop(%arg0: memref<f32>, %arg1: memref<f32>, %arg2: memref<f32>) {
    %0 = acc.copyin varPtr(%arg0 : memref<f32>) -> memref<f32>
    %1 = acc.copyin varPtr(%arg1 : memref<f32>) -> memref<f32> {dataClause = #acc<data_clause acc_copyin_readonly>}
    %2 = acc.copyin varPtr(%arg2 : memref<f32>) -> memref<f32> {dataClause = #acc<data_clause acc_copy>}
    %3 = acc.declare_enter dataOperands(%0, %1, %2 : memref<f32>, memref<f32>, memref<f32>)
    %4 = acc.create varPtr(%arg0 : memref<f32>) -> memref<f32>
    %5 = acc.create varPtr(%arg1 : memref<f32>) -> memref<f32> {dataClause = #acc<data_clause acc_copyout>}
    %6 = acc.present varPtr(%arg2 : memref<f32>) -> memref<f32>
    %7 = acc.declare_enter dataOperands(%4, %5, %6 : memref<f32>, memref<f32>, memref<f32>)
    %8 = acc.deviceptr varPtr(%arg0 : memref<f32>) -> memref<f32>
    %9 = acc.declare_device_resident varPtr(%arg1 : memref<f32>) -> memref<f32>
    %10 = acc.declare_link varPtr(%arg2 : memref<f32>) -> memref<f32>
    %11 = acc.declare_enter dataOperands(%8, %9, %10 : memref<f32>, memref<f32>, memref<f32>)
    acc.declare_exit dataOperands(%9, %10 : memref<f32>, memref<f32>)
    acc.delete accPtr(%9 : memref<f32>) {dataClause = #acc<data_clause acc_declare_device_resident>}
    acc.delete accPtr(%10 : memref<f32>) {dataClause = #acc<data_clause acc_declare_link>}
    acc.declare_exit dataOperands(%4, %5, %6 : memref<f32>, memref<f32>, memref<f32>)
    acc.delete accPtr(%4 : memref<f32>) {dataClause = #acc<data_clause acc_create>}
    acc.copyout accPtr(%5 : memref<f32>) to varPtr(%arg1 : memref<f32>)
    acc.delete accPtr(%6 : memref<f32>) {dataClause = #acc<data_clause acc_present>}
    acc.declare_exit dataOperands(%0, %1, %2 : memref<f32>, memref<f32>, memref<f32>)
    acc.delete accPtr(%0 : memref<f32>) {dataClause = #acc<data_clause acc_copyin>}
    acc.delete accPtr(%1 : memref<f32>) {dataClause = #acc<data_clause acc_copyin_readonly>}
    acc.copyout accPtr(%2 : memref<f32>) to varPtr(%arg2 : memref<f32>) {dataClause = #acc<data_clause acc_copy>}
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<f32>, memref<f32>, memref<f32>) -> (), sym_name = "testdeclareop"}> ({
  ^bb0(%arg0: memref<f32>, %arg1: memref<f32>, %arg2: memref<f32>):
    %0 = "acc.copyin"(%arg0) <{dataClause = #acc<data_clause acc_copyin>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %1 = "acc.copyin"(%arg1) <{dataClause = #acc<data_clause acc_copyin_readonly>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %2 = "acc.copyin"(%arg2) <{dataClause = #acc<data_clause acc_copy>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %3 = "acc.declare_enter"(%0, %1, %2) : (memref<f32>, memref<f32>, memref<f32>) -> !acc.declare_token
    %4 = "acc.create"(%arg0) <{dataClause = #acc<data_clause acc_create>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %5 = "acc.create"(%arg1) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %6 = "acc.present"(%arg2) <{dataClause = #acc<data_clause acc_present>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %7 = "acc.declare_enter"(%4, %5, %6) : (memref<f32>, memref<f32>, memref<f32>) -> !acc.declare_token
    %8 = "acc.deviceptr"(%arg0) <{dataClause = #acc<data_clause acc_deviceptr>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %9 = "acc.declare_device_resident"(%arg1) <{dataClause = #acc<data_clause acc_declare_device_resident>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %10 = "acc.declare_link"(%arg2) <{dataClause = #acc<data_clause acc_declare_link>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %11 = "acc.declare_enter"(%8, %9, %10) : (memref<f32>, memref<f32>, memref<f32>) -> !acc.declare_token
    "acc.declare_exit"(%9, %10) <{operandSegmentSizes = array<i32: 0, 2>}> : (memref<f32>, memref<f32>) -> ()
    "acc.delete"(%9) <{dataClause = #acc<data_clause acc_declare_device_resident>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (memref<f32>) -> ()
    "acc.delete"(%10) <{dataClause = #acc<data_clause acc_declare_link>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (memref<f32>) -> ()
    "acc.declare_exit"(%4, %5, %6) <{operandSegmentSizes = array<i32: 0, 3>}> : (memref<f32>, memref<f32>, memref<f32>) -> ()
    "acc.delete"(%4) <{dataClause = #acc<data_clause acc_create>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (memref<f32>) -> ()
    "acc.copyout"(%5, %arg1) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = f32}> : (memref<f32>, memref<f32>) -> ()
    "acc.delete"(%6) <{dataClause = #acc<data_clause acc_present>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (memref<f32>) -> ()
    "acc.declare_exit"(%0, %1, %2) <{operandSegmentSizes = array<i32: 0, 3>}> : (memref<f32>, memref<f32>, memref<f32>) -> ()
    "acc.delete"(%0) <{dataClause = #acc<data_clause acc_copyin>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (memref<f32>) -> ()
    "acc.delete"(%1) <{dataClause = #acc<data_clause acc_copyin_readonly>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (memref<f32>) -> ()
    "acc.copyout"(%2, %arg2) <{dataClause = #acc<data_clause acc_copy>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = f32}> : (memref<f32>, memref<f32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept declare_device_resident_cover_0 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<f32>, memref<f32>, memref<f32>) -> (), sym_name = "testdeclareop"}> ({
  ^bb0(%arg0: memref<f32>, %arg1: memref<f32>, %arg2: memref<f32>):
    %0 = "acc.copyin"(%arg0) <{dataClause = #acc<data_clause acc_copyin>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %1 = "acc.copyin"(%arg1) <{dataClause = #acc<data_clause acc_copyin_readonly>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %2 = "acc.copyin"(%arg2) <{dataClause = #acc<data_clause acc_copy>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %3 = "acc.declare_enter"(%0, %1, %2) : (memref<f32>, memref<f32>, memref<f32>) -> !acc.declare_token
    %4 = "acc.create"(%arg0) <{dataClause = #acc<data_clause acc_create>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %5 = "acc.create"(%arg1) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %6 = "acc.present"(%arg2) <{dataClause = #acc<data_clause acc_present>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %7 = "acc.declare_enter"(%4, %5, %6) : (memref<f32>, memref<f32>, memref<f32>) -> !acc.declare_token
    %8 = "acc.deviceptr"(%arg0) <{dataClause = #acc<data_clause acc_deviceptr>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %9 = "acc.declare_device_resident"(%arg1) <{dataClause = #acc<data_clause acc_declare_device_resident>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32, name = "x"}> : (memref<f32>) -> memref<f32>
    %10 = "acc.declare_link"(%arg2) <{dataClause = #acc<data_clause acc_declare_link>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %11 = "acc.declare_enter"(%8, %9, %10) : (memref<f32>, memref<f32>, memref<f32>) -> !acc.declare_token
    "acc.declare_exit"(%9, %10) <{operandSegmentSizes = array<i32: 0, 2>}> : (memref<f32>, memref<f32>) -> ()
    "acc.delete"(%9) <{dataClause = #acc<data_clause acc_declare_device_resident>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (memref<f32>) -> ()
    "acc.delete"(%10) <{dataClause = #acc<data_clause acc_declare_link>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (memref<f32>) -> ()
    "acc.declare_exit"(%4, %5, %6) <{operandSegmentSizes = array<i32: 0, 3>}> : (memref<f32>, memref<f32>, memref<f32>) -> ()
    "acc.delete"(%4) <{dataClause = #acc<data_clause acc_create>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (memref<f32>) -> ()
    "acc.copyout"(%5, %arg1) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = f32}> : (memref<f32>, memref<f32>) -> ()
    "acc.delete"(%6) <{dataClause = #acc<data_clause acc_present>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (memref<f32>) -> ()
    "acc.declare_exit"(%0, %1, %2) <{operandSegmentSizes = array<i32: 0, 3>}> : (memref<f32>, memref<f32>, memref<f32>) -> ()
    "acc.delete"(%0) <{dataClause = #acc<data_clause acc_copyin>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (memref<f32>) -> ()
    "acc.delete"(%1) <{dataClause = #acc<data_clause acc_copyin_readonly>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (memref<f32>) -> ()
    "acc.copyout"(%2, %arg2) <{dataClause = #acc<data_clause acc_copy>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = f32}> : (memref<f32>, memref<f32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @testdeclareop(%arg0: memref<f32>, %arg1: memref<f32>, %arg2: memref<f32>) {
    %0 = acc.copyin varPtr(%arg0 : memref<f32>) -> memref<f32>
    %1 = acc.copyin varPtr(%arg1 : memref<f32>) -> memref<f32> {dataClause = #acc<data_clause acc_copyin_readonly>}
    %2 = acc.copyin varPtr(%arg2 : memref<f32>) -> memref<f32> {dataClause = #acc<data_clause acc_copy>}
    %3 = acc.declare_enter dataOperands(%0, %1, %2 : memref<f32>, memref<f32>, memref<f32>)
    %4 = acc.create varPtr(%arg0 : memref<f32>) -> memref<f32>
    %5 = acc.create varPtr(%arg1 : memref<f32>) -> memref<f32> {dataClause = #acc<data_clause acc_copyout>}
    %6 = acc.present varPtr(%arg2 : memref<f32>) -> memref<f32>
    %7 = acc.declare_enter dataOperands(%4, %5, %6 : memref<f32>, memref<f32>, memref<f32>)
    %8 = acc.deviceptr varPtr(%arg0 : memref<f32>) -> memref<f32>
    %9 = acc.declare_device_resident varPtr(%arg1 : memref<f32>) -> memref<f32> {name = "x"}
    %10 = acc.declare_link varPtr(%arg2 : memref<f32>) -> memref<f32>
    %11 = acc.declare_enter dataOperands(%8, %9, %10 : memref<f32>, memref<f32>, memref<f32>)
    acc.declare_exit dataOperands(%9, %10 : memref<f32>, memref<f32>)
    acc.delete accPtr(%9 : memref<f32>) {dataClause = #acc<data_clause acc_declare_device_resident>}
    acc.delete accPtr(%10 : memref<f32>) {dataClause = #acc<data_clause acc_declare_link>}
    acc.declare_exit dataOperands(%4, %5, %6 : memref<f32>, memref<f32>, memref<f32>)
    acc.delete accPtr(%4 : memref<f32>) {dataClause = #acc<data_clause acc_create>}
    acc.copyout accPtr(%5 : memref<f32>) to varPtr(%arg1 : memref<f32>)
    acc.delete accPtr(%6 : memref<f32>) {dataClause = #acc<data_clause acc_present>}
    acc.declare_exit dataOperands(%0, %1, %2 : memref<f32>, memref<f32>, memref<f32>)
    acc.delete accPtr(%0 : memref<f32>) {dataClause = #acc<data_clause acc_copyin>}
    acc.delete accPtr(%1 : memref<f32>) {dataClause = #acc<data_clause acc_copyin_readonly>}
    acc.copyout accPtr(%2 : memref<f32>) to varPtr(%arg2 : memref<f32>) {dataClause = #acc<data_clause acc_copy>}
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<f32>, memref<f32>, memref<f32>) -> (), sym_name = "testdeclareop"}> ({
  ^bb0(%arg0: memref<f32>, %arg1: memref<f32>, %arg2: memref<f32>):
    %0 = "acc.copyin"(%arg0) <{dataClause = #acc<data_clause acc_copyin>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %1 = "acc.copyin"(%arg1) <{dataClause = #acc<data_clause acc_copyin_readonly>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %2 = "acc.copyin"(%arg2) <{dataClause = #acc<data_clause acc_copy>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %3 = "acc.declare_enter"(%0, %1, %2) : (memref<f32>, memref<f32>, memref<f32>) -> !acc.declare_token
    %4 = "acc.create"(%arg0) <{dataClause = #acc<data_clause acc_create>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %5 = "acc.create"(%arg1) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %6 = "acc.present"(%arg2) <{dataClause = #acc<data_clause acc_present>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %7 = "acc.declare_enter"(%4, %5, %6) : (memref<f32>, memref<f32>, memref<f32>) -> !acc.declare_token
    %8 = "acc.deviceptr"(%arg0) <{dataClause = #acc<data_clause acc_deviceptr>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %9 = "acc.declare_device_resident"(%arg1) <{dataClause = #acc<data_clause acc_declare_device_resident>, implicit = false, modifiers = #acc<data_clause_modifier none>, name = "x", operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %10 = "acc.declare_link"(%arg2) <{dataClause = #acc<data_clause acc_declare_link>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %11 = "acc.declare_enter"(%8, %9, %10) : (memref<f32>, memref<f32>, memref<f32>) -> !acc.declare_token
    "acc.declare_exit"(%9, %10) <{operandSegmentSizes = array<i32: 0, 2>}> : (memref<f32>, memref<f32>) -> ()
    "acc.delete"(%9) <{dataClause = #acc<data_clause acc_declare_device_resident>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (memref<f32>) -> ()
    "acc.delete"(%10) <{dataClause = #acc<data_clause acc_declare_link>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (memref<f32>) -> ()
    "acc.declare_exit"(%4, %5, %6) <{operandSegmentSizes = array<i32: 0, 3>}> : (memref<f32>, memref<f32>, memref<f32>) -> ()
    "acc.delete"(%4) <{dataClause = #acc<data_clause acc_create>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (memref<f32>) -> ()
    "acc.copyout"(%5, %arg1) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = f32}> : (memref<f32>, memref<f32>) -> ()
    "acc.delete"(%6) <{dataClause = #acc<data_clause acc_present>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (memref<f32>) -> ()
    "acc.declare_exit"(%0, %1, %2) <{operandSegmentSizes = array<i32: 0, 3>}> : (memref<f32>, memref<f32>, memref<f32>) -> ()
    "acc.delete"(%0) <{dataClause = #acc<data_clause acc_copyin>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (memref<f32>) -> ()
    "acc.delete"(%1) <{dataClause = #acc<data_clause acc_copyin_readonly>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (memref<f32>) -> ()
    "acc.copyout"(%2, %arg2) <{dataClause = #acc<data_clause acc_copy>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = f32}> : (memref<f32>, memref<f32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept declare_device_resident_cover_1 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<f32>, memref<f32>, memref<f32>) -> (), sym_name = "testdeclareop"}> ({
  ^bb0(%arg0: memref<f32>, %arg1: memref<f32>, %arg2: memref<f32>):
    %0 = "acc.copyin"(%arg0) <{dataClause = #acc<data_clause acc_copyin>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %1 = "acc.copyin"(%arg1) <{dataClause = #acc<data_clause acc_copyin_readonly>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %2 = "acc.copyin"(%arg2) <{dataClause = #acc<data_clause acc_copy>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %3 = "acc.declare_enter"(%0, %1, %2) : (memref<f32>, memref<f32>, memref<f32>) -> !acc.declare_token
    %4 = "acc.create"(%arg0) <{dataClause = #acc<data_clause acc_create>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %5 = "acc.create"(%arg1) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %6 = "acc.present"(%arg2) <{dataClause = #acc<data_clause acc_present>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %7 = "acc.declare_enter"(%4, %5, %6) : (memref<f32>, memref<f32>, memref<f32>) -> !acc.declare_token
    %8 = "acc.deviceptr"(%arg0) <{dataClause = #acc<data_clause acc_deviceptr>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %9 = "acc.declare_device_resident"(%arg1) <{dataClause = #acc<data_clause acc_declare_device_resident>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32, recipe = @f}> : (memref<f32>) -> memref<f32>
    %10 = "acc.declare_link"(%arg2) <{dataClause = #acc<data_clause acc_declare_link>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %11 = "acc.declare_enter"(%8, %9, %10) : (memref<f32>, memref<f32>, memref<f32>) -> !acc.declare_token
    "acc.declare_exit"(%9, %10) <{operandSegmentSizes = array<i32: 0, 2>}> : (memref<f32>, memref<f32>) -> ()
    "acc.delete"(%9) <{dataClause = #acc<data_clause acc_declare_device_resident>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (memref<f32>) -> ()
    "acc.delete"(%10) <{dataClause = #acc<data_clause acc_declare_link>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (memref<f32>) -> ()
    "acc.declare_exit"(%4, %5, %6) <{operandSegmentSizes = array<i32: 0, 3>}> : (memref<f32>, memref<f32>, memref<f32>) -> ()
    "acc.delete"(%4) <{dataClause = #acc<data_clause acc_create>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (memref<f32>) -> ()
    "acc.copyout"(%5, %arg1) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = f32}> : (memref<f32>, memref<f32>) -> ()
    "acc.delete"(%6) <{dataClause = #acc<data_clause acc_present>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (memref<f32>) -> ()
    "acc.declare_exit"(%0, %1, %2) <{operandSegmentSizes = array<i32: 0, 3>}> : (memref<f32>, memref<f32>, memref<f32>) -> ()
    "acc.delete"(%0) <{dataClause = #acc<data_clause acc_copyin>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (memref<f32>) -> ()
    "acc.delete"(%1) <{dataClause = #acc<data_clause acc_copyin_readonly>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (memref<f32>) -> ()
    "acc.copyout"(%2, %arg2) <{dataClause = #acc<data_clause acc_copy>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = f32}> : (memref<f32>, memref<f32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @testdeclareop(%arg0: memref<f32>, %arg1: memref<f32>, %arg2: memref<f32>) {
    %0 = acc.copyin varPtr(%arg0 : memref<f32>) -> memref<f32>
    %1 = acc.copyin varPtr(%arg1 : memref<f32>) -> memref<f32> {dataClause = #acc<data_clause acc_copyin_readonly>}
    %2 = acc.copyin varPtr(%arg2 : memref<f32>) -> memref<f32> {dataClause = #acc<data_clause acc_copy>}
    %3 = acc.declare_enter dataOperands(%0, %1, %2 : memref<f32>, memref<f32>, memref<f32>)
    %4 = acc.create varPtr(%arg0 : memref<f32>) -> memref<f32>
    %5 = acc.create varPtr(%arg1 : memref<f32>) -> memref<f32> {dataClause = #acc<data_clause acc_copyout>}
    %6 = acc.present varPtr(%arg2 : memref<f32>) -> memref<f32>
    %7 = acc.declare_enter dataOperands(%4, %5, %6 : memref<f32>, memref<f32>, memref<f32>)
    %8 = acc.deviceptr varPtr(%arg0 : memref<f32>) -> memref<f32>
    %9 = acc.declare_device_resident varPtr(%arg1 : memref<f32>) recipe(@f) -> memref<f32>
    %10 = acc.declare_link varPtr(%arg2 : memref<f32>) -> memref<f32>
    %11 = acc.declare_enter dataOperands(%8, %9, %10 : memref<f32>, memref<f32>, memref<f32>)
    acc.declare_exit dataOperands(%9, %10 : memref<f32>, memref<f32>)
    acc.delete accPtr(%9 : memref<f32>) {dataClause = #acc<data_clause acc_declare_device_resident>}
    acc.delete accPtr(%10 : memref<f32>) {dataClause = #acc<data_clause acc_declare_link>}
    acc.declare_exit dataOperands(%4, %5, %6 : memref<f32>, memref<f32>, memref<f32>)
    acc.delete accPtr(%4 : memref<f32>) {dataClause = #acc<data_clause acc_create>}
    acc.copyout accPtr(%5 : memref<f32>) to varPtr(%arg1 : memref<f32>)
    acc.delete accPtr(%6 : memref<f32>) {dataClause = #acc<data_clause acc_present>}
    acc.declare_exit dataOperands(%0, %1, %2 : memref<f32>, memref<f32>, memref<f32>)
    acc.delete accPtr(%0 : memref<f32>) {dataClause = #acc<data_clause acc_copyin>}
    acc.delete accPtr(%1 : memref<f32>) {dataClause = #acc<data_clause acc_copyin_readonly>}
    acc.copyout accPtr(%2 : memref<f32>) to varPtr(%arg2 : memref<f32>) {dataClause = #acc<data_clause acc_copy>}
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<f32>, memref<f32>, memref<f32>) -> (), sym_name = "testdeclareop"}> ({
  ^bb0(%arg0: memref<f32>, %arg1: memref<f32>, %arg2: memref<f32>):
    %0 = "acc.copyin"(%arg0) <{dataClause = #acc<data_clause acc_copyin>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %1 = "acc.copyin"(%arg1) <{dataClause = #acc<data_clause acc_copyin_readonly>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %2 = "acc.copyin"(%arg2) <{dataClause = #acc<data_clause acc_copy>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %3 = "acc.declare_enter"(%0, %1, %2) : (memref<f32>, memref<f32>, memref<f32>) -> !acc.declare_token
    %4 = "acc.create"(%arg0) <{dataClause = #acc<data_clause acc_create>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %5 = "acc.create"(%arg1) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %6 = "acc.present"(%arg2) <{dataClause = #acc<data_clause acc_present>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %7 = "acc.declare_enter"(%4, %5, %6) : (memref<f32>, memref<f32>, memref<f32>) -> !acc.declare_token
    %8 = "acc.deviceptr"(%arg0) <{dataClause = #acc<data_clause acc_deviceptr>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %9 = "acc.declare_device_resident"(%arg1) <{dataClause = #acc<data_clause acc_declare_device_resident>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, recipe = @f, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %10 = "acc.declare_link"(%arg2) <{dataClause = #acc<data_clause acc_declare_link>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %11 = "acc.declare_enter"(%8, %9, %10) : (memref<f32>, memref<f32>, memref<f32>) -> !acc.declare_token
    "acc.declare_exit"(%9, %10) <{operandSegmentSizes = array<i32: 0, 2>}> : (memref<f32>, memref<f32>) -> ()
    "acc.delete"(%9) <{dataClause = #acc<data_clause acc_declare_device_resident>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (memref<f32>) -> ()
    "acc.delete"(%10) <{dataClause = #acc<data_clause acc_declare_link>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (memref<f32>) -> ()
    "acc.declare_exit"(%4, %5, %6) <{operandSegmentSizes = array<i32: 0, 3>}> : (memref<f32>, memref<f32>, memref<f32>) -> ()
    "acc.delete"(%4) <{dataClause = #acc<data_clause acc_create>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (memref<f32>) -> ()
    "acc.copyout"(%5, %arg1) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = f32}> : (memref<f32>, memref<f32>) -> ()
    "acc.delete"(%6) <{dataClause = #acc<data_clause acc_present>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (memref<f32>) -> ()
    "acc.declare_exit"(%0, %1, %2) <{operandSegmentSizes = array<i32: 0, 3>}> : (memref<f32>, memref<f32>, memref<f32>) -> ()
    "acc.delete"(%0) <{dataClause = #acc<data_clause acc_copyin>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (memref<f32>) -> ()
    "acc.delete"(%1) <{dataClause = #acc<data_clause acc_copyin_readonly>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (memref<f32>) -> ()
    "acc.copyout"(%2, %arg2) <{dataClause = #acc<data_clause acc_copy>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = f32}> : (memref<f32>, memref<f32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept declare_device_resident_cover_4 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<f32>, memref<f32>, memref<f32>) -> (), sym_name = "testdeclareop"}> ({
  ^bb0(%arg0: memref<f32>, %arg1: memref<f32>, %arg2: memref<f32>):
    %0 = "acc.copyin"(%arg0) <{dataClause = #acc<data_clause acc_copyin>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %1 = "acc.copyin"(%arg1) <{dataClause = #acc<data_clause acc_copyin_readonly>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %2 = "acc.copyin"(%arg2) <{dataClause = #acc<data_clause acc_copy>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %3 = "acc.declare_enter"(%0, %1, %2) : (memref<f32>, memref<f32>, memref<f32>) -> !acc.declare_token
    %4 = "acc.create"(%arg0) <{dataClause = #acc<data_clause acc_create>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %5 = "acc.create"(%arg1) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %6 = "acc.present"(%arg2) <{dataClause = #acc<data_clause acc_present>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %7 = "acc.declare_enter"(%4, %5, %6) : (memref<f32>, memref<f32>, memref<f32>) -> !acc.declare_token
    %8 = "acc.deviceptr"(%arg0) <{dataClause = #acc<data_clause acc_deviceptr>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %9 = "acc.declare_device_resident"(%arg1, %arg0) <{dataClause = #acc<data_clause acc_declare_device_resident>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = f32}> : (memref<f32>, memref<f32>) -> memref<f32>
    %10 = "acc.declare_link"(%arg2) <{dataClause = #acc<data_clause acc_declare_link>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %11 = "acc.declare_enter"(%8, %9, %10) : (memref<f32>, memref<f32>, memref<f32>) -> !acc.declare_token
    "acc.declare_exit"(%9, %10) <{operandSegmentSizes = array<i32: 0, 2>}> : (memref<f32>, memref<f32>) -> ()
    "acc.delete"(%9) <{dataClause = #acc<data_clause acc_declare_device_resident>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (memref<f32>) -> ()
    "acc.delete"(%10) <{dataClause = #acc<data_clause acc_declare_link>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (memref<f32>) -> ()
    "acc.declare_exit"(%4, %5, %6) <{operandSegmentSizes = array<i32: 0, 3>}> : (memref<f32>, memref<f32>, memref<f32>) -> ()
    "acc.delete"(%4) <{dataClause = #acc<data_clause acc_create>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (memref<f32>) -> ()
    "acc.copyout"(%5, %arg1) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = f32}> : (memref<f32>, memref<f32>) -> ()
    "acc.delete"(%6) <{dataClause = #acc<data_clause acc_present>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (memref<f32>) -> ()
    "acc.declare_exit"(%0, %1, %2) <{operandSegmentSizes = array<i32: 0, 3>}> : (memref<f32>, memref<f32>, memref<f32>) -> ()
    "acc.delete"(%0) <{dataClause = #acc<data_clause acc_copyin>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (memref<f32>) -> ()
    "acc.delete"(%1) <{dataClause = #acc<data_clause acc_copyin_readonly>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (memref<f32>) -> ()
    "acc.copyout"(%2, %arg2) <{dataClause = #acc<data_clause acc_copy>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = f32}> : (memref<f32>, memref<f32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @testdeclareop(%arg0: memref<f32>, %arg1: memref<f32>, %arg2: memref<f32>) {
    %0 = acc.copyin varPtr(%arg0 : memref<f32>) -> memref<f32>
    %1 = acc.copyin varPtr(%arg1 : memref<f32>) -> memref<f32> {dataClause = #acc<data_clause acc_copyin_readonly>}
    %2 = acc.copyin varPtr(%arg2 : memref<f32>) -> memref<f32> {dataClause = #acc<data_clause acc_copy>}
    %3 = acc.declare_enter dataOperands(%0, %1, %2 : memref<f32>, memref<f32>, memref<f32>)
    %4 = acc.create varPtr(%arg0 : memref<f32>) -> memref<f32>
    %5 = acc.create varPtr(%arg1 : memref<f32>) -> memref<f32> {dataClause = #acc<data_clause acc_copyout>}
    %6 = acc.present varPtr(%arg2 : memref<f32>) -> memref<f32>
    %7 = acc.declare_enter dataOperands(%4, %5, %6 : memref<f32>, memref<f32>, memref<f32>)
    %8 = acc.deviceptr varPtr(%arg0 : memref<f32>) -> memref<f32>
    %9 = acc.declare_device_resident varPtr(%arg1 : memref<f32>) varPtrPtr(%arg0 : memref<f32>) -> memref<f32>
    %10 = acc.declare_link varPtr(%arg2 : memref<f32>) -> memref<f32>
    %11 = acc.declare_enter dataOperands(%8, %9, %10 : memref<f32>, memref<f32>, memref<f32>)
    acc.declare_exit dataOperands(%9, %10 : memref<f32>, memref<f32>)
    acc.delete accPtr(%9 : memref<f32>) {dataClause = #acc<data_clause acc_declare_device_resident>}
    acc.delete accPtr(%10 : memref<f32>) {dataClause = #acc<data_clause acc_declare_link>}
    acc.declare_exit dataOperands(%4, %5, %6 : memref<f32>, memref<f32>, memref<f32>)
    acc.delete accPtr(%4 : memref<f32>) {dataClause = #acc<data_clause acc_create>}
    acc.copyout accPtr(%5 : memref<f32>) to varPtr(%arg1 : memref<f32>)
    acc.delete accPtr(%6 : memref<f32>) {dataClause = #acc<data_clause acc_present>}
    acc.declare_exit dataOperands(%0, %1, %2 : memref<f32>, memref<f32>, memref<f32>)
    acc.delete accPtr(%0 : memref<f32>) {dataClause = #acc<data_clause acc_copyin>}
    acc.delete accPtr(%1 : memref<f32>) {dataClause = #acc<data_clause acc_copyin_readonly>}
    acc.copyout accPtr(%2 : memref<f32>) to varPtr(%arg2 : memref<f32>) {dataClause = #acc<data_clause acc_copy>}
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<f32>, memref<f32>, memref<f32>) -> (), sym_name = "testdeclareop"}> ({
  ^bb0(%arg0: memref<f32>, %arg1: memref<f32>, %arg2: memref<f32>):
    %0 = "acc.copyin"(%arg0) <{dataClause = #acc<data_clause acc_copyin>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %1 = "acc.copyin"(%arg1) <{dataClause = #acc<data_clause acc_copyin_readonly>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %2 = "acc.copyin"(%arg2) <{dataClause = #acc<data_clause acc_copy>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %3 = "acc.declare_enter"(%0, %1, %2) : (memref<f32>, memref<f32>, memref<f32>) -> !acc.declare_token
    %4 = "acc.create"(%arg0) <{dataClause = #acc<data_clause acc_create>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %5 = "acc.create"(%arg1) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %6 = "acc.present"(%arg2) <{dataClause = #acc<data_clause acc_present>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %7 = "acc.declare_enter"(%4, %5, %6) : (memref<f32>, memref<f32>, memref<f32>) -> !acc.declare_token
    %8 = "acc.deviceptr"(%arg0) <{dataClause = #acc<data_clause acc_deviceptr>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %9 = "acc.declare_device_resident"(%arg1, %arg0) <{dataClause = #acc<data_clause acc_declare_device_resident>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = f32}> : (memref<f32>, memref<f32>) -> memref<f32>
    %10 = "acc.declare_link"(%arg2) <{dataClause = #acc<data_clause acc_declare_link>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %11 = "acc.declare_enter"(%8, %9, %10) : (memref<f32>, memref<f32>, memref<f32>) -> !acc.declare_token
    "acc.declare_exit"(%9, %10) <{operandSegmentSizes = array<i32: 0, 2>}> : (memref<f32>, memref<f32>) -> ()
    "acc.delete"(%9) <{dataClause = #acc<data_clause acc_declare_device_resident>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (memref<f32>) -> ()
    "acc.delete"(%10) <{dataClause = #acc<data_clause acc_declare_link>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (memref<f32>) -> ()
    "acc.declare_exit"(%4, %5, %6) <{operandSegmentSizes = array<i32: 0, 3>}> : (memref<f32>, memref<f32>, memref<f32>) -> ()
    "acc.delete"(%4) <{dataClause = #acc<data_clause acc_create>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (memref<f32>) -> ()
    "acc.copyout"(%5, %arg1) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = f32}> : (memref<f32>, memref<f32>) -> ()
    "acc.delete"(%6) <{dataClause = #acc<data_clause acc_present>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (memref<f32>) -> ()
    "acc.declare_exit"(%0, %1, %2) <{operandSegmentSizes = array<i32: 0, 3>}> : (memref<f32>, memref<f32>, memref<f32>) -> ()
    "acc.delete"(%0) <{dataClause = #acc<data_clause acc_copyin>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (memref<f32>) -> ()
    "acc.delete"(%1) <{dataClause = #acc<data_clause acc_copyin_readonly>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (memref<f32>) -> ()
    "acc.copyout"(%2, %arg2) <{dataClause = #acc<data_clause acc_copy>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = f32}> : (memref<f32>, memref<f32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify declare_device_resident_cover_5 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<f32>, memref<f32>, memref<f32>) -> (), sym_name = "testdeclareop"}> ({
  ^bb0(%arg0: memref<f32>, %arg1: memref<f32>, %arg2: memref<f32>):
    %0 = "acc.copyin"(%arg0) <{dataClause = #acc<data_clause acc_copyin>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %1 = "acc.copyin"(%arg1) <{dataClause = #acc<data_clause acc_copyin_readonly>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %2 = "acc.copyin"(%arg2) <{dataClause = #acc<data_clause acc_copy>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %3 = "acc.declare_enter"(%0, %1, %2) : (memref<f32>, memref<f32>, memref<f32>) -> !acc.declare_token
    %4 = "acc.create"(%arg0) <{dataClause = #acc<data_clause acc_create>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %5 = "acc.create"(%arg1) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %6 = "acc.present"(%arg2) <{dataClause = #acc<data_clause acc_present>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %7 = "acc.declare_enter"(%4, %5, %6) : (memref<f32>, memref<f32>, memref<f32>) -> !acc.declare_token
    %8 = "acc.deviceptr"(%arg0) <{dataClause = #acc<data_clause acc_deviceptr>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %9 = "acc.declare_device_resident"(%arg1, %arg0) <{dataClause = #acc<data_clause acc_declare_device_resident>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 1>, structured = true, varType = f32}> : (memref<f32>, memref<f32>) -> memref<f32>
    %10 = "acc.declare_link"(%arg2) <{dataClause = #acc<data_clause acc_declare_link>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %11 = "acc.declare_enter"(%8, %9, %10) : (memref<f32>, memref<f32>, memref<f32>) -> !acc.declare_token
    "acc.declare_exit"(%9, %10) <{operandSegmentSizes = array<i32: 0, 2>}> : (memref<f32>, memref<f32>) -> ()
    "acc.delete"(%9) <{dataClause = #acc<data_clause acc_declare_device_resident>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (memref<f32>) -> ()
    "acc.delete"(%10) <{dataClause = #acc<data_clause acc_declare_link>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (memref<f32>) -> ()
    "acc.declare_exit"(%4, %5, %6) <{operandSegmentSizes = array<i32: 0, 3>}> : (memref<f32>, memref<f32>, memref<f32>) -> ()
    "acc.delete"(%4) <{dataClause = #acc<data_clause acc_create>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (memref<f32>) -> ()
    "acc.copyout"(%5, %arg1) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = f32}> : (memref<f32>, memref<f32>) -> ()
    "acc.delete"(%6) <{dataClause = #acc<data_clause acc_present>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (memref<f32>) -> ()
    "acc.declare_exit"(%0, %1, %2) <{operandSegmentSizes = array<i32: 0, 3>}> : (memref<f32>, memref<f32>, memref<f32>) -> ()
    "acc.delete"(%0) <{dataClause = #acc<data_clause acc_copyin>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (memref<f32>) -> ()
    "acc.delete"(%1) <{dataClause = #acc<data_clause acc_copyin_readonly>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (memref<f32>) -> ()
    "acc.copyout"(%2, %arg2) <{dataClause = #acc<data_clause acc_copy>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = f32}> : (memref<f32>, memref<f32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'acc.declare_device_resident' op operand #1 must be variadic of integer or index, but got 'memref<f32>'"#,
        }
        reject_verify declare_device_resident_cover_6 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<f32>, memref<f32>, memref<f32>) -> (), sym_name = "testdeclareop"}> ({
  ^bb0(%arg0: memref<f32>, %arg1: memref<f32>, %arg2: memref<f32>):
    %0 = "acc.copyin"(%arg0) <{dataClause = #acc<data_clause acc_copyin>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %1 = "acc.copyin"(%arg1) <{dataClause = #acc<data_clause acc_copyin_readonly>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %2 = "acc.copyin"(%arg2) <{dataClause = #acc<data_clause acc_copy>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %3 = "acc.declare_enter"(%0, %1, %2) : (memref<f32>, memref<f32>, memref<f32>) -> !acc.declare_token
    %4 = "acc.create"(%arg0) <{dataClause = #acc<data_clause acc_create>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %5 = "acc.create"(%arg1) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %6 = "acc.present"(%arg2) <{dataClause = #acc<data_clause acc_present>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %7 = "acc.declare_enter"(%4, %5, %6) : (memref<f32>, memref<f32>, memref<f32>) -> !acc.declare_token
    %8 = "acc.deviceptr"(%arg0) <{dataClause = #acc<data_clause acc_deviceptr>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %9 = "acc.declare_device_resident"(%arg1, %arg0) <{dataClause = #acc<data_clause acc_declare_device_resident>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 1, 0>, structured = true, varType = f32}> : (memref<f32>, memref<f32>) -> memref<f32>
    %10 = "acc.declare_link"(%arg2) <{dataClause = #acc<data_clause acc_declare_link>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %11 = "acc.declare_enter"(%8, %9, %10) : (memref<f32>, memref<f32>, memref<f32>) -> !acc.declare_token
    "acc.declare_exit"(%9, %10) <{operandSegmentSizes = array<i32: 0, 2>}> : (memref<f32>, memref<f32>) -> ()
    "acc.delete"(%9) <{dataClause = #acc<data_clause acc_declare_device_resident>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (memref<f32>) -> ()
    "acc.delete"(%10) <{dataClause = #acc<data_clause acc_declare_link>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (memref<f32>) -> ()
    "acc.declare_exit"(%4, %5, %6) <{operandSegmentSizes = array<i32: 0, 3>}> : (memref<f32>, memref<f32>, memref<f32>) -> ()
    "acc.delete"(%4) <{dataClause = #acc<data_clause acc_create>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (memref<f32>) -> ()
    "acc.copyout"(%5, %arg1) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = f32}> : (memref<f32>, memref<f32>) -> ()
    "acc.delete"(%6) <{dataClause = #acc<data_clause acc_present>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (memref<f32>) -> ()
    "acc.declare_exit"(%0, %1, %2) <{operandSegmentSizes = array<i32: 0, 3>}> : (memref<f32>, memref<f32>, memref<f32>) -> ()
    "acc.delete"(%0) <{dataClause = #acc<data_clause acc_copyin>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (memref<f32>) -> ()
    "acc.delete"(%1) <{dataClause = #acc<data_clause acc_copyin_readonly>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (memref<f32>) -> ()
    "acc.copyout"(%2, %arg2) <{dataClause = #acc<data_clause acc_copy>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = f32}> : (memref<f32>, memref<f32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'acc.declare_device_resident' op operand #1 must be variadic of Type for representing acc data clause bounds information, but got 'memref<f32>'"#,
        }
        accept declare_device_resident_cover_2 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<f32>, memref<f32>, memref<f32>) -> (), sym_name = "testdeclareop"}> ({
  ^bb0(%arg0: memref<f32>, %arg1: memref<f32>, %arg2: memref<f32>):
    %0 = "acc.copyin"(%arg0) <{dataClause = #acc<data_clause acc_copyin>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %1 = "acc.copyin"(%arg1) <{dataClause = #acc<data_clause acc_copyin_readonly>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %2 = "acc.copyin"(%arg2) <{dataClause = #acc<data_clause acc_copy>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %3 = "acc.declare_enter"(%0, %1, %2) : (memref<f32>, memref<f32>, memref<f32>) -> !acc.declare_token
    %4 = "acc.create"(%arg0) <{dataClause = #acc<data_clause acc_create>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %5 = "acc.create"(%arg1) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %6 = "acc.present"(%arg2) <{dataClause = #acc<data_clause acc_present>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %7 = "acc.declare_enter"(%4, %5, %6) : (memref<f32>, memref<f32>, memref<f32>) -> !acc.declare_token
    %8 = "acc.deviceptr"(%arg0) <{dataClause = #acc<data_clause acc_deviceptr>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %9 = "acc.declare_device_resident"(%arg1) <{dataClause = #acc<data_clause acc_declare_device_resident>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32, asyncOnly = []}> : (memref<f32>) -> memref<f32>
    %10 = "acc.declare_link"(%arg2) <{dataClause = #acc<data_clause acc_declare_link>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %11 = "acc.declare_enter"(%8, %9, %10) : (memref<f32>, memref<f32>, memref<f32>) -> !acc.declare_token
    "acc.declare_exit"(%9, %10) <{operandSegmentSizes = array<i32: 0, 2>}> : (memref<f32>, memref<f32>) -> ()
    "acc.delete"(%9) <{dataClause = #acc<data_clause acc_declare_device_resident>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (memref<f32>) -> ()
    "acc.delete"(%10) <{dataClause = #acc<data_clause acc_declare_link>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (memref<f32>) -> ()
    "acc.declare_exit"(%4, %5, %6) <{operandSegmentSizes = array<i32: 0, 3>}> : (memref<f32>, memref<f32>, memref<f32>) -> ()
    "acc.delete"(%4) <{dataClause = #acc<data_clause acc_create>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (memref<f32>) -> ()
    "acc.copyout"(%5, %arg1) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = f32}> : (memref<f32>, memref<f32>) -> ()
    "acc.delete"(%6) <{dataClause = #acc<data_clause acc_present>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (memref<f32>) -> ()
    "acc.declare_exit"(%0, %1, %2) <{operandSegmentSizes = array<i32: 0, 3>}> : (memref<f32>, memref<f32>, memref<f32>) -> ()
    "acc.delete"(%0) <{dataClause = #acc<data_clause acc_copyin>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (memref<f32>) -> ()
    "acc.delete"(%1) <{dataClause = #acc<data_clause acc_copyin_readonly>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (memref<f32>) -> ()
    "acc.copyout"(%2, %arg2) <{dataClause = #acc<data_clause acc_copy>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = f32}> : (memref<f32>, memref<f32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @testdeclareop(%arg0: memref<f32>, %arg1: memref<f32>, %arg2: memref<f32>) {
    %0 = acc.copyin varPtr(%arg0 : memref<f32>) -> memref<f32>
    %1 = acc.copyin varPtr(%arg1 : memref<f32>) -> memref<f32> {dataClause = #acc<data_clause acc_copyin_readonly>}
    %2 = acc.copyin varPtr(%arg2 : memref<f32>) -> memref<f32> {dataClause = #acc<data_clause acc_copy>}
    %3 = acc.declare_enter dataOperands(%0, %1, %2 : memref<f32>, memref<f32>, memref<f32>)
    %4 = acc.create varPtr(%arg0 : memref<f32>) -> memref<f32>
    %5 = acc.create varPtr(%arg1 : memref<f32>) -> memref<f32> {dataClause = #acc<data_clause acc_copyout>}
    %6 = acc.present varPtr(%arg2 : memref<f32>) -> memref<f32>
    %7 = acc.declare_enter dataOperands(%4, %5, %6 : memref<f32>, memref<f32>, memref<f32>)
    %8 = acc.deviceptr varPtr(%arg0 : memref<f32>) -> memref<f32>
    %9 = acc.declare_device_resident varPtr(%arg1 : memref<f32>) async() -> memref<f32>
    %10 = acc.declare_link varPtr(%arg2 : memref<f32>) -> memref<f32>
    %11 = acc.declare_enter dataOperands(%8, %9, %10 : memref<f32>, memref<f32>, memref<f32>)
    acc.declare_exit dataOperands(%9, %10 : memref<f32>, memref<f32>)
    acc.delete accPtr(%9 : memref<f32>) {dataClause = #acc<data_clause acc_declare_device_resident>}
    acc.delete accPtr(%10 : memref<f32>) {dataClause = #acc<data_clause acc_declare_link>}
    acc.declare_exit dataOperands(%4, %5, %6 : memref<f32>, memref<f32>, memref<f32>)
    acc.delete accPtr(%4 : memref<f32>) {dataClause = #acc<data_clause acc_create>}
    acc.copyout accPtr(%5 : memref<f32>) to varPtr(%arg1 : memref<f32>)
    acc.delete accPtr(%6 : memref<f32>) {dataClause = #acc<data_clause acc_present>}
    acc.declare_exit dataOperands(%0, %1, %2 : memref<f32>, memref<f32>, memref<f32>)
    acc.delete accPtr(%0 : memref<f32>) {dataClause = #acc<data_clause acc_copyin>}
    acc.delete accPtr(%1 : memref<f32>) {dataClause = #acc<data_clause acc_copyin_readonly>}
    acc.copyout accPtr(%2 : memref<f32>) to varPtr(%arg2 : memref<f32>) {dataClause = #acc<data_clause acc_copy>}
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<f32>, memref<f32>, memref<f32>) -> (), sym_name = "testdeclareop"}> ({
  ^bb0(%arg0: memref<f32>, %arg1: memref<f32>, %arg2: memref<f32>):
    %0 = "acc.copyin"(%arg0) <{dataClause = #acc<data_clause acc_copyin>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %1 = "acc.copyin"(%arg1) <{dataClause = #acc<data_clause acc_copyin_readonly>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %2 = "acc.copyin"(%arg2) <{dataClause = #acc<data_clause acc_copy>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %3 = "acc.declare_enter"(%0, %1, %2) : (memref<f32>, memref<f32>, memref<f32>) -> !acc.declare_token
    %4 = "acc.create"(%arg0) <{dataClause = #acc<data_clause acc_create>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %5 = "acc.create"(%arg1) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %6 = "acc.present"(%arg2) <{dataClause = #acc<data_clause acc_present>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %7 = "acc.declare_enter"(%4, %5, %6) : (memref<f32>, memref<f32>, memref<f32>) -> !acc.declare_token
    %8 = "acc.deviceptr"(%arg0) <{dataClause = #acc<data_clause acc_deviceptr>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %9 = "acc.declare_device_resident"(%arg1) <{asyncOnly = [], dataClause = #acc<data_clause acc_declare_device_resident>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %10 = "acc.declare_link"(%arg2) <{dataClause = #acc<data_clause acc_declare_link>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %11 = "acc.declare_enter"(%8, %9, %10) : (memref<f32>, memref<f32>, memref<f32>) -> !acc.declare_token
    "acc.declare_exit"(%9, %10) <{operandSegmentSizes = array<i32: 0, 2>}> : (memref<f32>, memref<f32>) -> ()
    "acc.delete"(%9) <{dataClause = #acc<data_clause acc_declare_device_resident>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (memref<f32>) -> ()
    "acc.delete"(%10) <{dataClause = #acc<data_clause acc_declare_link>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (memref<f32>) -> ()
    "acc.declare_exit"(%4, %5, %6) <{operandSegmentSizes = array<i32: 0, 3>}> : (memref<f32>, memref<f32>, memref<f32>) -> ()
    "acc.delete"(%4) <{dataClause = #acc<data_clause acc_create>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (memref<f32>) -> ()
    "acc.copyout"(%5, %arg1) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = f32}> : (memref<f32>, memref<f32>) -> ()
    "acc.delete"(%6) <{dataClause = #acc<data_clause acc_present>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (memref<f32>) -> ()
    "acc.declare_exit"(%0, %1, %2) <{operandSegmentSizes = array<i32: 0, 3>}> : (memref<f32>, memref<f32>, memref<f32>) -> ()
    "acc.delete"(%0) <{dataClause = #acc<data_clause acc_copyin>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (memref<f32>) -> ()
    "acc.delete"(%1) <{dataClause = #acc<data_clause acc_copyin_readonly>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (memref<f32>) -> ()
    "acc.copyout"(%2, %arg2) <{dataClause = #acc<data_clause acc_copy>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = f32}> : (memref<f32>, memref<f32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept declare_device_resident_cover_3 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<f32>, memref<f32>, memref<f32>) -> (), sym_name = "testdeclareop"}> ({
  ^bb0(%arg0: memref<f32>, %arg1: memref<f32>, %arg2: memref<f32>):
    %0 = "acc.copyin"(%arg0) <{dataClause = #acc<data_clause acc_copyin>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %1 = "acc.copyin"(%arg1) <{dataClause = #acc<data_clause acc_copyin_readonly>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %2 = "acc.copyin"(%arg2) <{dataClause = #acc<data_clause acc_copy>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %3 = "acc.declare_enter"(%0, %1, %2) : (memref<f32>, memref<f32>, memref<f32>) -> !acc.declare_token
    %4 = "acc.create"(%arg0) <{dataClause = #acc<data_clause acc_create>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %5 = "acc.create"(%arg1) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %6 = "acc.present"(%arg2) <{dataClause = #acc<data_clause acc_present>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %7 = "acc.declare_enter"(%4, %5, %6) : (memref<f32>, memref<f32>, memref<f32>) -> !acc.declare_token
    %8 = "acc.deviceptr"(%arg0) <{dataClause = #acc<data_clause acc_deviceptr>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %9 = "acc.declare_device_resident"(%arg1) <{dataClause = #acc<data_clause acc_declare_device_resident>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32, asyncOperandsDeviceType = []}> : (memref<f32>) -> memref<f32>
    %10 = "acc.declare_link"(%arg2) <{dataClause = #acc<data_clause acc_declare_link>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %11 = "acc.declare_enter"(%8, %9, %10) : (memref<f32>, memref<f32>, memref<f32>) -> !acc.declare_token
    "acc.declare_exit"(%9, %10) <{operandSegmentSizes = array<i32: 0, 2>}> : (memref<f32>, memref<f32>) -> ()
    "acc.delete"(%9) <{dataClause = #acc<data_clause acc_declare_device_resident>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (memref<f32>) -> ()
    "acc.delete"(%10) <{dataClause = #acc<data_clause acc_declare_link>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (memref<f32>) -> ()
    "acc.declare_exit"(%4, %5, %6) <{operandSegmentSizes = array<i32: 0, 3>}> : (memref<f32>, memref<f32>, memref<f32>) -> ()
    "acc.delete"(%4) <{dataClause = #acc<data_clause acc_create>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (memref<f32>) -> ()
    "acc.copyout"(%5, %arg1) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = f32}> : (memref<f32>, memref<f32>) -> ()
    "acc.delete"(%6) <{dataClause = #acc<data_clause acc_present>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (memref<f32>) -> ()
    "acc.declare_exit"(%0, %1, %2) <{operandSegmentSizes = array<i32: 0, 3>}> : (memref<f32>, memref<f32>, memref<f32>) -> ()
    "acc.delete"(%0) <{dataClause = #acc<data_clause acc_copyin>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (memref<f32>) -> ()
    "acc.delete"(%1) <{dataClause = #acc<data_clause acc_copyin_readonly>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (memref<f32>) -> ()
    "acc.copyout"(%2, %arg2) <{dataClause = #acc<data_clause acc_copy>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = f32}> : (memref<f32>, memref<f32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @testdeclareop(%arg0: memref<f32>, %arg1: memref<f32>, %arg2: memref<f32>) {
    %0 = acc.copyin varPtr(%arg0 : memref<f32>) -> memref<f32>
    %1 = acc.copyin varPtr(%arg1 : memref<f32>) -> memref<f32> {dataClause = #acc<data_clause acc_copyin_readonly>}
    %2 = acc.copyin varPtr(%arg2 : memref<f32>) -> memref<f32> {dataClause = #acc<data_clause acc_copy>}
    %3 = acc.declare_enter dataOperands(%0, %1, %2 : memref<f32>, memref<f32>, memref<f32>)
    %4 = acc.create varPtr(%arg0 : memref<f32>) -> memref<f32>
    %5 = acc.create varPtr(%arg1 : memref<f32>) -> memref<f32> {dataClause = #acc<data_clause acc_copyout>}
    %6 = acc.present varPtr(%arg2 : memref<f32>) -> memref<f32>
    %7 = acc.declare_enter dataOperands(%4, %5, %6 : memref<f32>, memref<f32>, memref<f32>)
    %8 = acc.deviceptr varPtr(%arg0 : memref<f32>) -> memref<f32>
    %9 = acc.declare_device_resident varPtr(%arg1 : memref<f32>) async() -> memref<f32>
    %10 = acc.declare_link varPtr(%arg2 : memref<f32>) -> memref<f32>
    %11 = acc.declare_enter dataOperands(%8, %9, %10 : memref<f32>, memref<f32>, memref<f32>)
    acc.declare_exit dataOperands(%9, %10 : memref<f32>, memref<f32>)
    acc.delete accPtr(%9 : memref<f32>) {dataClause = #acc<data_clause acc_declare_device_resident>}
    acc.delete accPtr(%10 : memref<f32>) {dataClause = #acc<data_clause acc_declare_link>}
    acc.declare_exit dataOperands(%4, %5, %6 : memref<f32>, memref<f32>, memref<f32>)
    acc.delete accPtr(%4 : memref<f32>) {dataClause = #acc<data_clause acc_create>}
    acc.copyout accPtr(%5 : memref<f32>) to varPtr(%arg1 : memref<f32>)
    acc.delete accPtr(%6 : memref<f32>) {dataClause = #acc<data_clause acc_present>}
    acc.declare_exit dataOperands(%0, %1, %2 : memref<f32>, memref<f32>, memref<f32>)
    acc.delete accPtr(%0 : memref<f32>) {dataClause = #acc<data_clause acc_copyin>}
    acc.delete accPtr(%1 : memref<f32>) {dataClause = #acc<data_clause acc_copyin_readonly>}
    acc.copyout accPtr(%2 : memref<f32>) to varPtr(%arg2 : memref<f32>) {dataClause = #acc<data_clause acc_copy>}
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<f32>, memref<f32>, memref<f32>) -> (), sym_name = "testdeclareop"}> ({
  ^bb0(%arg0: memref<f32>, %arg1: memref<f32>, %arg2: memref<f32>):
    %0 = "acc.copyin"(%arg0) <{dataClause = #acc<data_clause acc_copyin>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %1 = "acc.copyin"(%arg1) <{dataClause = #acc<data_clause acc_copyin_readonly>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %2 = "acc.copyin"(%arg2) <{dataClause = #acc<data_clause acc_copy>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %3 = "acc.declare_enter"(%0, %1, %2) : (memref<f32>, memref<f32>, memref<f32>) -> !acc.declare_token
    %4 = "acc.create"(%arg0) <{dataClause = #acc<data_clause acc_create>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %5 = "acc.create"(%arg1) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %6 = "acc.present"(%arg2) <{dataClause = #acc<data_clause acc_present>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %7 = "acc.declare_enter"(%4, %5, %6) : (memref<f32>, memref<f32>, memref<f32>) -> !acc.declare_token
    %8 = "acc.deviceptr"(%arg0) <{dataClause = #acc<data_clause acc_deviceptr>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %9 = "acc.declare_device_resident"(%arg1) <{asyncOperandsDeviceType = [], dataClause = #acc<data_clause acc_declare_device_resident>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %10 = "acc.declare_link"(%arg2) <{dataClause = #acc<data_clause acc_declare_link>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %11 = "acc.declare_enter"(%8, %9, %10) : (memref<f32>, memref<f32>, memref<f32>) -> !acc.declare_token
    "acc.declare_exit"(%9, %10) <{operandSegmentSizes = array<i32: 0, 2>}> : (memref<f32>, memref<f32>) -> ()
    "acc.delete"(%9) <{dataClause = #acc<data_clause acc_declare_device_resident>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (memref<f32>) -> ()
    "acc.delete"(%10) <{dataClause = #acc<data_clause acc_declare_link>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (memref<f32>) -> ()
    "acc.declare_exit"(%4, %5, %6) <{operandSegmentSizes = array<i32: 0, 3>}> : (memref<f32>, memref<f32>, memref<f32>) -> ()
    "acc.delete"(%4) <{dataClause = #acc<data_clause acc_create>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (memref<f32>) -> ()
    "acc.copyout"(%5, %arg1) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = f32}> : (memref<f32>, memref<f32>) -> ()
    "acc.delete"(%6) <{dataClause = #acc<data_clause acc_present>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (memref<f32>) -> ()
    "acc.declare_exit"(%0, %1, %2) <{operandSegmentSizes = array<i32: 0, 3>}> : (memref<f32>, memref<f32>, memref<f32>) -> ()
    "acc.delete"(%0) <{dataClause = #acc<data_clause acc_copyin>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (memref<f32>) -> ()
    "acc.delete"(%1) <{dataClause = #acc<data_clause acc_copyin_readonly>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (memref<f32>) -> ()
    "acc.copyout"(%2, %arg2) <{dataClause = #acc<data_clause acc_copy>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = f32}> : (memref<f32>, memref<f32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
