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
#[mlir::op("gpu.binary", format = "$sym_name custom<OffloadingHandler>($offloadingHandler) attr-dict $objects", ods("sym_name" = C::Str))]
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
        reject_verify binary_cover_1 {
            input: r#""builtin.module"() ({
  "gpu.binary"() <{objects = [#gpu.object<#nvvm.target, "0">, #gpu.object<#nvvm.target, "1">], sym_name = "kernel_module"}> : () -> ()
}) : () -> ()

"#,
            error: r#"PLEASE submit a bug report to https://github.com/llvm/llvm-project/issues/ and include the crash backtrace and instructions to reproduce the bug.
Stack dump:
0.	Program arguments: /Users/jw238/llvm-project/build-mlir/bin/mlir-opt -
Stack dump without symbol names (ensure you have llvm-symbolizer in your PATH or set the environment var `LLVM_SYMBOLIZER_PATH` to point to it):
0  mlir-opt                 0x0000000102c99d74 llvm::sys::PrintStackTrace(llvm::raw_ostream&, int) + 56
1  mlir-opt                 0x0000000102c973f4 llvm::sys::RunSignalHandlers() + 172
2  mlir-opt                 0x0000000102c9a850 SignalHandler(int, __siginfo*, void*) + 328
3  libsystem_platform.dylib 0x0000000189769744 _sigtramp + 56
4  mlir-opt                 0x0000000107732840 (anonymous namespace)::AliasInitializer::visit(mlir::Attribute, bool, bool) + 224
5  mlir-opt                 0x0000000107732840 (anonymous namespace)::AliasInitializer::visit(mlir::Attribute, bool, bool) + 224
6  mlir-opt                 0x0000000105ff76fc mlir::gpu::BinaryOp::print(mlir::OpAsmPrinter&) + 464
7  mlir-opt                 0x00000001060a923c mlir::RegisteredOperationName::Model<mlir::gpu::BinaryOp>::printAssembly(mlir::Operation*, mlir::OpAsmPrinter&, llvm::StringRef) + 60
8  mlir-opt                 0x0000000107733224 (anonymous namespace)::DummyAliasOperationPrinter::print(mlir::Block*, bool, bool) + 236
9  mlir-opt                 0x00000001077311dc (anonymous namespace)::DummyAliasOperationPrinter::printRegion(mlir::Region&, bool, bool, bool) + 64
10 mlir-opt                 0x000000010777e2f0 mlir::ModuleOp::print(mlir::OpAsmPrinter&) + 412
11 mlir-opt                 0x000000010777f4a0 mlir::RegisteredOperationName::Model<mlir::ModuleOp>::printAssembly(mlir::Operation*, mlir::OpAsmPrinter&, llvm::StringRef) + 60
12 mlir-opt                 0x000000010772d020 mlir::detail::AsmStateImpl::initializeAliases(mlir::Operation*) + 308
13 mlir-opt                 0x000000010772bf8c mlir::Operation::print(llvm::raw_ostream&, mlir::AsmState&) + 168
14 mlir-opt                 0x0000000102cf8174 performActions(llvm::raw_ostream&, std::__1::shared_ptr<llvm::SourceMgr> const&, mlir::MLIRContext*, mlir::MlirOptMainConfig const&) + 2984
15 mlir-opt                 0x0000000102cf7538 llvm::LogicalResult llvm::function_ref<llvm::LogicalResult (std::__1::unique_ptr<llvm::MemoryBuffer, std::__1::default_delete<llvm::MemoryBuffer>>, llvm::MemoryBufferRef const&, llvm::raw_ostream&)>::callback_fn<mlir::MlirOptMain(llvm::raw_ostream&, std::__1::unique_ptr<llvm::MemoryBuffer, std::__1::default_delete<llvm::MemoryBuffer>>, mlir::DialectRegistry&, mlir::MlirOptMainConfig const&)::$_0>(long, std::__1::unique_ptr<llvm::MemoryBuffer, std::__1::default_delete<llvm::MemoryBuffer>>, llvm::MemoryBufferRef const&, llvm::raw_ostream&) + 712
16 mlir-opt                 0x00000001077fcd44 mlir::splitAndProcessBuffer(std::__1::unique_ptr<llvm::MemoryBuffer, std::__1::default_delete<llvm::MemoryBuffer>>, llvm::function_ref<llvm::LogicalResult (std::__1::unique_ptr<llvm::MemoryBuffer, std::__1::default_delete<llvm::MemoryBuffer>>, llvm::MemoryBufferRef const&, llvm::raw_ostream&)>, llvm::raw_ostream&, llvm::StringRef, llvm::StringRef) + 268
17 mlir-opt                 0x0000000102cf0ae4 mlir::MlirOptMain(llvm::raw_ostream&, std::__1::unique_ptr<llvm::MemoryBuffer, std::__1::default_delete<llvm::MemoryBuffer>>, mlir::DialectRegistry&, mlir::MlirOptMainConfig const&) + 456
18 mlir-opt                 0x0000000102cf0fc4 mlir::MlirOptMain(int, char**, llvm::StringRef, llvm::StringRef, mlir::DialectRegistry&) + 388
19 mlir-opt                 0x0000000102cf1234 mlir::MlirOptMain(int, char**, llvm::StringRef, mlir::DialectRegistry&) + 212
20 mlir-opt                 0x00000001029a5970 main + 160
21 dyld                     0x00000001893944e4 start + 6992"#,
        }
    }
}
