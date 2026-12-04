#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.INTEL.SubgroupBlockWrite`: See extension SPV_INTEL_subgroups
///
/// Writes one or more components of Data for each invocation in the subgroup
/// from the specified Ptr as a block operation.
///
/// The data is written strided, so the first value is written to:
/// Ptr[ SubgroupLocalInvocationId ]
///
/// and the second value written is:
/// Ptr[ SubgroupLocalInvocationId + SubgroupMaxSize ]
/// etc.
///
/// The type of Ptr must be a pointer type, and must point to a scalar type.
///
/// The component type of Data must be equal to the type pointed to by Ptr.
///
/// <!-- End of AutoGen section -->
///
/// ```text
/// subgroup-block-write-INTEL-op ::= ssa-id `=` `spirv.INTEL.SubgroupBlockWrite`
///                   storage-class ssa_use `,` ssa-use `:` spirv-element-type
/// ```
///
/// #### Example:
///
/// ```mlir
/// spirv.INTEL.SubgroupBlockWrite "StorageBuffer" %ptr, %value : i32
/// ```
///
/// Generic form only (custom C++ syntax).
#[mlir::op("spirv.INTEL.SubgroupBlockWrite")]
pub struct INTELSubgroupBlockWriteOp<'a> {
    #[slot(ptr_ty)]
    pub ptr: ValueId,
    #[slot(value_ty)]
    pub value: ValueId,
    pub ptr_ty: Type<'a>,
    pub value_ty: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept intel_subgroupblockwrite_doc {
            input: r#"func.func @f(%ptr: !spirv.ptr<i32, StorageBuffer>, %value: i32) {
  spirv.INTEL.SubgroupBlockWrite "StorageBuffer" %ptr, %value : i32
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: !spirv.ptr<i32, StorageBuffer>, %arg1: i32) {
    spirv.INTEL.SubgroupBlockWrite %arg0, %arg1 : i32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!spirv.ptr<i32, StorageBuffer>, i32) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !spirv.ptr<i32, StorageBuffer>, %arg1: i32):
    "spirv.INTEL.SubgroupBlockWrite"(%arg0, %arg1) : (!spirv.ptr<i32, StorageBuffer>, i32) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
