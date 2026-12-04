#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `amdgpu.tensor_load_to_lds`: Load tensors from global memory to LDS.
///
/// Load tensors of up to five dimensions from global memory to LDS.
///
/// This operation was introduced in gfx1250.
#[mlir::op(
    "amdgpu.tensor_load_to_lds",
    format = "$desc attr-dict `:` qualified(type($desc))",
    effects(
        write(op),
        read(op)
    ),
    types("desc" = Tp::Dialect("amdgpu.tdm_descriptor"))
)]
pub struct TensorLoadToLDSOp<'a> {
    #[slot(desc_ty)]
    pub desc: ValueId,
    #[dtype(is = "!amdgpu.tdm_descriptor")]
    pub desc_ty: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept tensor_load_to_lds_doc {
            input: r#"func.func @f(%descriptor: !amdgpu.tdm_descriptor) {
  amdgpu.tensor_load_to_lds %descriptor : !amdgpu.tdm_descriptor
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: !amdgpu.tdm_descriptor) {
    amdgpu.tensor_load_to_lds %arg0 : !amdgpu.tdm_descriptor
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!amdgpu.tdm_descriptor) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !amdgpu.tdm_descriptor):
    "amdgpu.tensor_load_to_lds"(%arg0) : (!amdgpu.tdm_descriptor) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
