#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `amdgpu.tensor_store_from_lds`: Store tensors from LDS to global memory.
///
/// Store tensors of up to five dimensions from LDS to global memory.
///
/// This operation was introduced in gfx1250.
#[mlir::op(
    "amdgpu.tensor_store_from_lds",
    format = "$desc attr-dict `:` qualified(type($desc))",
    effects(
        write(op),
        read(op)
    ),
    types("desc" = Tp::Dialect("amdgpu.tdm_descriptor"))
)]
pub struct TensorStoreFromLDSOp<'a> {
    #[slot(desc_ty)]
    pub desc: ValueId,
    #[dtype(is = "!amdgpu.tdm_descriptor")]
    pub desc_ty: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept tensor_store_from_lds_upstream {
            input: r#"func.func @tensor_store_from_lds(%desc: !amdgpu.tdm_descriptor) {
  amdgpu.tensor_store_from_lds %desc : !amdgpu.tdm_descriptor
  func.return
}
"#,
            custom: r#"module {
  func.func @tensor_store_from_lds(%arg0: !amdgpu.tdm_descriptor) {
    amdgpu.tensor_store_from_lds %arg0 : !amdgpu.tdm_descriptor
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!amdgpu.tdm_descriptor) -> (), sym_name = "tensor_store_from_lds"}> ({
  ^bb0(%arg0: !amdgpu.tdm_descriptor):
    "amdgpu.tensor_store_from_lds"(%arg0) : (!amdgpu.tdm_descriptor) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
