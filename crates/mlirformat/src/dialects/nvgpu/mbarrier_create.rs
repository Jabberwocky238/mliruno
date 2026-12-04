#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvgpu.mbarrier.create`: Creates a `nvgpu.mbarrier` object.
///
/// The Op generates one or more `mbarrier` object, which is a barrier created in
/// shared memory and supports various synchronization behaviors for threads.
///
/// The `mbarrier` object has the following type and alignment requirements:
///   Type: .b64, Alignment: 8, Memory space: .shared
///
/// Example:
/// ```mlir
///   %barrier = nvgpu.mbarrier.create -> !nvgpu.mbarrier.barrier<memorySpace = #gpu.address_space<workgroup>>
/// ```
#[mlir::op(
    "nvgpu.mbarrier.create",
    format = "attr-dict `->` type($barriers)",
    results(barriers),
    types("barriers" = Tp::Dialect("nvgpu.mbarrier.group"))
)]
pub struct MBarrierCreateOp<'a> {
    #[dtype(strip = "nvgpu.mbarrier.group")]
    pub barriers: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept mbarrier_create_doc {
            input: r#"%mbars = nvgpu.mbarrier.create -> !nvgpu.mbarrier.group<memorySpace = #gpu.address_space<workgroup>, num_barriers = 10>
"#,
            custom: r#"module {
  %0 = nvgpu.mbarrier.create -> <memorySpace = #gpu.address_space<workgroup>, num_barriers = 10>
}

"#,
            generic: r#""builtin.module"() ({
  %0 = "nvgpu.mbarrier.create"() : () -> !nvgpu.mbarrier.group<memorySpace = #gpu.address_space<workgroup>, num_barriers = 10>
}) : () -> ()

"#,
        }
    }
}
