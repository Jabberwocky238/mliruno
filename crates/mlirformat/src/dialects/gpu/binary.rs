#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `gpu.binary`: An Op for storing serialized GPU binary objects.
///
/// GPU binaries provide a semantic mechanism for storing GPU objects,
/// e.g. the result of compiling a GPU module to an object file.
///
/// This operation has 3 arguments:
///  - The name of the binary.
///  - An optional attribute implementing the offloading LLVM translation interface.
///  - An array of GPU object attributes.
///
/// During translation, the offloading attribute will be called for translating
/// GPU `binary` and `launch_func` operations. The default offloading handler is:
/// `#gpu.select_object`, this handler selects the first object from the array
/// and embeds it as a string.
///
/// Examples:
/// ```text
///   // Selects the first object.
///   gpu.binary @myobject [#gpu.object<...>, #gpu.object<...>]
///   // Uses the `#foo.my_handler` for handling the binary during translation.
///   gpu.binary @myobject <#foo.my_handler> [#gpu.object<...>, #gpu.object<...>]
///   // Selects the object with the `#rocdl.target` target attribute.
///   gpu.binary @myobject <#gpu.select_object<#rocdl.target>> [#gpu.object<...>, #gpu.object<#rocdl.target, ...>]
/// ```
#[mlir::op(
    "gpu.binary",
    format = "$sym_name custom<OffloadingHandler>($offloadingHandler) attr-dict $objects",
    ods("sym_name" = C::Str)
)]
pub struct BinaryOp<'a> {
    #[attr(symbol)]
    pub sym_name: Attribute<'a>,
    #[attr(name = "offloadingHandler")]
    pub offloading_handler: Option<Attribute<'a>>,
    pub objects: Attribute<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept binary_accept_0 {
            input: r#"module {
  gpu.binary @kernel_module <#gpu.select_object<1>> [#gpu.object<#nvvm.target, "0">, #gpu.object<#nvvm.target, "1">]
}
"#,
            custom: r#"module {
  gpu.binary @kernel_module <#gpu.select_object<1 : i64>> [#gpu.object<#nvvm.target, "0">, #gpu.object<#nvvm.target, "1">]
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.binary"() <{objects = [#gpu.object<#nvvm.target, "0">, #gpu.object<#nvvm.target, "1">], offloadingHandler = #gpu.select_object<1 : i64>, sym_name = "kernel_module"}> : () -> ()
}) : () -> ()

"#,
        }
        accept binary_accept_1 {
            input: r#"module {
  gpu.binary @kernel_module <#gpu.select_object<#rocdl.target>> [#gpu.object<#nvvm.target, "NVPTX">, #gpu.object<#rocdl.target, "AMDGPU">]
}
"#,
            custom: r#"module {
  gpu.binary @kernel_module <#gpu.select_object<#rocdl.target>> [#gpu.object<#nvvm.target, "NVPTX">, #gpu.object<#rocdl.target, "AMDGPU">]
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.binary"() <{objects = [#gpu.object<#nvvm.target, "NVPTX">, #gpu.object<#rocdl.target, "AMDGPU">], offloadingHandler = #gpu.select_object<#rocdl.target>, sym_name = "kernel_module"}> : () -> ()
}) : () -> ()

"#,
        }
        accept binary_accept_2 {
            input: r#"module attributes {gpu.container_module} {
  gpu.binary @cuda_device_mod  [#gpu.object<#nvvm.target, properties = {section = "__nv_rel_fatbin"}, "BLOB">]
}
"#,
            custom: r#"module attributes {gpu.container_module} {
  gpu.binary @cuda_device_mod  [#gpu.object<#nvvm.target, properties = {section = "__nv_rel_fatbin"}, "BLOB">]
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.binary"() <{objects = [#gpu.object<#nvvm.target, properties = {section = "__nv_rel_fatbin"}, "BLOB">], offloadingHandler = #gpu.select_object, sym_name = "cuda_device_mod"}> : () -> ()
}) {gpu.container_module} : () -> ()

"#,
        }
        accept binary_cover_0 {
            input: r#"gpu.binary @kernel_attrs_2 [
    #gpu.object<#rocdl.target<chip = "gfx900">,
      kernels = #gpu.kernel_table<[
        #gpu.kernel_metadata<"z_kernel", () -> ()>,
        #gpu.kernel_metadata<"m_kernel", () -> ()>,
        #gpu.kernel_metadata<"a_kernel", () -> ()>
      ]>,
      bin = "BLOB">
  ]
"#,
            custom: r#"module {
  gpu.binary @kernel_attrs_2  [#gpu.object<#rocdl.target, kernels = <[#gpu.kernel_metadata<"a_kernel", () -> ()>, #gpu.kernel_metadata<"m_kernel", () -> ()>, #gpu.kernel_metadata<"z_kernel", () -> ()>]>, bin = "BLOB">]
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.binary"() <{objects = [#gpu.object<#rocdl.target, kernels = <[#gpu.kernel_metadata<"a_kernel", () -> ()>, #gpu.kernel_metadata<"m_kernel", () -> ()>, #gpu.kernel_metadata<"z_kernel", () -> ()>]>, bin = "BLOB">], offloadingHandler = #gpu.select_object, sym_name = "kernel_attrs_2"}> : () -> ()
}) : () -> ()

"#,
        }
    }
}

impl<'a> crate::SymbolOpInterface<'a> for BinaryOp<'a> {}
