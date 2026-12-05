#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.GenericCastToPtrExplicit`: Attempts to explicitly convert Pointer to Storage storage-class pointer     value.
///
/// Result Type must be an OpTypePointer. Its Storage Class must be Storage.
///
/// Pointer must have a type of OpTypePointer whose Type is the same as the
/// Type of Result Type.Pointer must point to the Generic Storage Class. If
/// the cast fails, the instruction result is an OpConstantNull pointer in
/// the Storage Storage Class.
///
/// Storage must be one of the following literal values from Storage Class:
/// Workgroup, CrossWorkgroup, or Function.
///
/// <!-- End of AutoGen section -->
///
/// #### Example:
///
/// ```mlir
/// %1 = spirv.GenericCastToPtrExplicit %0 : !spirv.ptr<f32, Generic> to
///      !spirv.ptr<f32, CrossWorkgroup>
/// ```
#[mlir::op(
    "spirv.GenericCastToPtrExplicit",
    verifier,
    format = "$pointer attr-dict `:` type($pointer) `to` type($result)",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    types(
        "pointer" = Tp::Dialect("spirv.ptr"),
        "result" = Tp::Dialect("spirv.ptr")
    )
)]
pub struct GenericCastToPtrExplicitOp<'a> {
    #[slot(pointer_ty)]
    pub pointer: ValueId,
    pub pointer_ty: Type<'a>,
    pub result: Type<'a>,
}

impl<'a> crate::VerifyOp<'a> for GenericCastToPtrExplicitOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let ssa = v.ssa();
            super::Rules::ptr_cast(ssa, op, false)?;
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept genericcasttoptrexplicit_accept_0 {
            input: r#"func.func @genericcasttoptrexplicit1(%arg0 : !spirv.ptr<vector<2xi32>, Generic>) {
  %0 = spirv.GenericCastToPtrExplicit %arg0 : !spirv.ptr<vector<2xi32>, Generic> to !spirv.ptr<vector<2xi32>, CrossWorkgroup>
  return
}
"#,
            custom: r#"module {
  func.func @genericcasttoptrexplicit1(%arg0: !spirv.ptr<vector<2xi32>, Generic>) {
    %0 = spirv.GenericCastToPtrExplicit %arg0 : !spirv.ptr<vector<2xi32>, Generic> to !spirv.ptr<vector<2xi32>, CrossWorkgroup>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!spirv.ptr<vector<2xi32>, Generic>) -> (), sym_name = "genericcasttoptrexplicit1"}> ({
  ^bb0(%arg0: !spirv.ptr<vector<2xi32>, Generic>):
    %0 = "spirv.GenericCastToPtrExplicit"(%arg0) : (!spirv.ptr<vector<2xi32>, Generic>) -> !spirv.ptr<vector<2xi32>, CrossWorkgroup>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept genericcasttoptrexplicit_accept_1 {
            input: r#"spirv.module Physical64 OpenCL requires #spirv.vce<v1.0, [Kernel, Linkage, GenericPointer], []> {
  spirv.func @ptr_cast_to_generic(%arg0 : !spirv.ptr<f32, CrossWorkgroup>) "None" {
    %0 = spirv.PtrCastToGeneric %arg0 : !spirv.ptr<f32, CrossWorkgroup> to !spirv.ptr<f32, Generic>
    spirv.Return
  }
  spirv.func @generic_cast_to_ptr(%arg0 : !spirv.ptr<vector<2xi32>, Generic>) "None" {
    %0 = spirv.GenericCastToPtr %arg0 : !spirv.ptr<vector<2xi32>, Generic> to !spirv.ptr<vector<2xi32>, CrossWorkgroup>
    spirv.Return
  }
  spirv.func @generic_cast_to_ptr_explicit(%arg0 : !spirv.ptr<vector<2xi32>, Generic>) "None" {
    %0 = spirv.GenericCastToPtrExplicit %arg0 : !spirv.ptr<vector<2xi32>, Generic> to !spirv.ptr<vector<2xi32>, CrossWorkgroup>
    spirv.Return
  }
}
"#,
            custom: r#"module {
  spirv.module Physical64 OpenCL requires #spirv.vce<v1.0, [Kernel, Linkage, GenericPointer], []> {
    spirv.func @ptr_cast_to_generic(%arg0: !spirv.ptr<f32, CrossWorkgroup>) "None" {
      %0 = spirv.PtrCastToGeneric %arg0 : !spirv.ptr<f32, CrossWorkgroup> to !spirv.ptr<f32, Generic>
      spirv.Return
    }
    spirv.func @generic_cast_to_ptr(%arg0: !spirv.ptr<vector<2xi32>, Generic>) "None" {
      %0 = spirv.GenericCastToPtr %arg0 : !spirv.ptr<vector<2xi32>, Generic> to !spirv.ptr<vector<2xi32>, CrossWorkgroup>
      spirv.Return
    }
    spirv.func @generic_cast_to_ptr_explicit(%arg0: !spirv.ptr<vector<2xi32>, Generic>) "None" {
      %0 = spirv.GenericCastToPtrExplicit %arg0 : !spirv.ptr<vector<2xi32>, Generic> to !spirv.ptr<vector<2xi32>, CrossWorkgroup>
      spirv.Return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Physical64>, memory_model = #spirv.memory_model<OpenCL>, vce_triple = #spirv.vce<v1.0, [Kernel, Linkage, GenericPointer], []>}> ({
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (!spirv.ptr<f32, CrossWorkgroup>) -> (), sym_name = "ptr_cast_to_generic"}> ({
    ^bb0(%arg2: !spirv.ptr<f32, CrossWorkgroup>):
      %2 = "spirv.PtrCastToGeneric"(%arg2) : (!spirv.ptr<f32, CrossWorkgroup>) -> !spirv.ptr<f32, Generic>
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (!spirv.ptr<vector<2xi32>, Generic>) -> (), sym_name = "generic_cast_to_ptr"}> ({
    ^bb0(%arg1: !spirv.ptr<vector<2xi32>, Generic>):
      %1 = "spirv.GenericCastToPtr"(%arg1) : (!spirv.ptr<vector<2xi32>, Generic>) -> !spirv.ptr<vector<2xi32>, CrossWorkgroup>
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (!spirv.ptr<vector<2xi32>, Generic>) -> (), sym_name = "generic_cast_to_ptr_explicit"}> ({
    ^bb0(%arg0: !spirv.ptr<vector<2xi32>, Generic>):
      %0 = "spirv.GenericCastToPtrExplicit"(%arg0) : (!spirv.ptr<vector<2xi32>, Generic>) -> !spirv.ptr<vector<2xi32>, CrossWorkgroup>
      "spirv.Return"() : () -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify genericcasttoptrexplicit_reject_verify_2 {
            input: r#"func.func @genericcasttoptrexplicit4(%arg0 : !spirv.ptr<f32, Generic>) {
  %0 = spirv.GenericCastToPtrExplicit %arg0 : !spirv.ptr<f32, Generic> to !spirv.ptr<vector<2xi32>, Workgroup>
  return
}
"#,
            error: r#"'spirv.GenericCastToPtrExplicit' op pointer operand's pointee type must have the same as the op result type, but found 'f32' vs 'vector<2xi32>'"#,
        }
    }
}
