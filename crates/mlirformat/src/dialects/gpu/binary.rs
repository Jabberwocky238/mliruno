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
