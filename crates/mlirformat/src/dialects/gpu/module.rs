#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `gpu.module`: A top level compilation unit containing code to be run on a GPU.
///
/// GPU module contains code that is intended to be run on a GPU. A host device
/// can launch this code through a gpu.launc_func that creates a fully
/// qualified symbol through the gpu.module's symbol and a gpu.func symbol
/// contained in the gpu.module.
///
/// The module's top-level scope is modeled by a single region with a single
/// block. GPU modules are required to have a name that is used for symbol
/// resolution by the gpu.launch_func operation.
///
/// Using an op with a region to define a GPU module enables "embedding" GPU
/// modules with SIMT execution models in other dialects in a clean manner and
/// allows filtering of code regions to execute passes on only code intended to
/// or not intended to be run on the separate device.
///
/// Modules can contain zero or more target attributes. These attributes encode
/// how to transform modules into binary strings and are used by the
/// `gpu-module-to-binary` pass to transform modules into GPU binaries.
///
/// Modules can contain an optional `OffloadingTranslationAttr` attribute. This
/// attribute will be used during the `gpu-module-to-binary` pass to specify the
/// `OffloadingTranslationAttr` used when creating the `gpu.binary` operation.
///
/// ```text
/// gpu.module @symbol_name {
///   gpu.func {}
///     ...
/// }
/// // Module with offloading handler and target attributes.
/// gpu.module @symbol_name2 <#gpu.select_object<1>> [
///     #nvvm.target,
///     #rocdl.target<chip = "gfx90a">] {
///   gpu.func {}
///     ...
/// }
/// ```
#[mlir::op(
    "gpu.module",
    format = "$sym_name (`<` $offloadingHandler^ `>`)? ($targets^)? attr-dict-with-keyword $bodyRegion",
    traits(
        HasDefaultDLTIDataLayout,
        HasOnlyGraphRegion,
        IsIsolatedFromAbove,
        NoRegionArguments,
        NoTerminator,
        SingleBlock,
        SymbolTable
    ),
    ods("sym_name" = C::Str)
)]
pub struct GPUModuleOp<'a> {
    #[attr(symbol)]
    pub sym_name: Attribute<'a>,
    pub targets: Option<Attribute<'a>>,
    #[attr(name = "offloadingHandler")]
    pub offloading_handler: Option<Attribute<'a>>,
    #[region(name = "bodyRegion")]
    pub body_region: RegionId,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept module_accept_0 {
            input: r#"gpu.module @xevm_module [#xevm.target<O = 3, chip = "pvc">]{
}
"#,
            custom: r#"module {
  gpu.module @xevm_module [#xevm.target<O = 3, chip = "pvc">] {
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "xevm_module", targets = [#xevm.target<O = 3, chip = "pvc">]}> ({
  ^bb0:
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept module_accept_1 {
            input: r#"gpu.module @kernels {
  gpu.func @foo() kernel {
    gpu.return
  }
}
"#,
            custom: r#"module {
  gpu.module @kernels {
    gpu.func @foo() kernel {
      gpu.return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "kernels"}> ({
    "gpu.func"() <{function_type = () -> (), kernel}> ({
      "gpu.return"() : () -> ()
    }) {sym_name = "foo"} : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept module_accept_2 {
            input: r#"gpu.module @test_custom_data_layout attributes {llvm.data_layout = "e"} {

}
"#,
            custom: r#"module {
  gpu.module @test_custom_data_layout attributes {llvm.data_layout = "e"} {
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "test_custom_data_layout"}> ({
  ^bb0:
  }) {llvm.data_layout = "e"} : () -> ()
}) : () -> ()

"#,
        }
        accept module_cover_0 {
            input: r#"gpu.module @module_with_offload_handler <#gpu.select_object<0>> [#nvvm.target] {
}

// Test kernel attributes
"#,
            custom: r#"module {
  gpu.module @module_with_offload_handler<#gpu.select_object<0 : i64>> [#nvvm.target] {
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{offloadingHandler = #gpu.select_object<0 : i64>, sym_name = "module_with_offload_handler", targets = [#nvvm.target]}> ({
  ^bb0:
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}

impl<'a> crate::SymbolOpInterface<'a> for GPUModuleOp<'a> {}
