#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `ptr.type_offset`: Type offset operation
///
/// The `type_offset` operation produces an int or index-typed SSA value
/// equal to a target-specific constant representing the offset of a single
/// element of the given type.
///
/// Example:
///
/// ```mlir
/// // Return the offset between two f32 stored in memory
/// %0 = ptr.type_offset f32 : index
/// // Return the offset between two memref descriptors stored in memory
/// %1 = ptr.type_offset memref<12 x f64> : i32
/// ```
#[mlir::op(
    "ptr.type_offset",
    format = "$elementType attr-dict `:` type($result)",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    ods("elementType" = C::Type(None)),
    types("result" = Tp::Or(&[
        Tp::Int(
            None,
            Some(Sign::Signless)
        ),
        Tp::Index
    ]))
)]
pub struct TypeOffsetOp<'a> {
    #[attr(name = "elementType")]
    pub element_type: Attribute<'a>,
    pub result: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept type_offset_written {
            input: r#"func.func @f() {
  %r = "ptr.type_offset"() <{elementType = i32}> : () -> i32
  return
}
"#,
            custom: r#"module {
  func.func @f() {
    %0 = ptr.type_offset i32 : i32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "f"}> ({
    %0 = "ptr.type_offset"() <{elementType = i32}> : () -> i32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
