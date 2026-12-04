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
#[mlir::op("gpu.module", format = "$sym_name (`<` $offloadingHandler^ `>`)? ($targets^)? attr-dict-with-keyword $bodyRegion", traits(HasDefaultDLTIDataLayout, HasOnlyGraphRegion, IsIsolatedFromAbove, NoRegionArguments, NoTerminator, SingleBlock, SymbolTable), ods("sym_name" = C::Str))]
pub struct GPUModuleOp<'a> {
    #[attr(symbol)]
    pub sym_name: Attribute<'a>,
    pub targets: Option<Attribute<'a>>,
    #[attr(name = "offloadingHandler")]
    pub offloading_handler: Option<Attribute<'a>>,
    #[region(name = "bodyRegion")]
    pub body_region: RegionId,
}
