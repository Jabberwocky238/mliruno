#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// This operation uses a `tag` to uniquely identify an MLIR block in a
/// function. The same tag is used by `llvm.blockaddress` in order to compute
/// the target address.
///
/// A given function should have at most one `llvm.blocktag` operation with a
/// given `tag`. This operation cannot be used as a terminator.
///
/// Example:
///
/// ```mlir
/// llvm.func @f() -> !llvm.ptr {
///   %addr = llvm.blockaddress <function = @f, tag = <id = 1>> : !llvm.ptr
///   llvm.br ^bb1
/// ^bb1:
///   llvm.blocktag <id = 1>
///   llvm.return %addr : !llvm.ptr
/// }
/// ```
#[mlir::op("llvm.blocktag", format = "$tag attr-dict")]
pub struct BlockTagOp<'a> {
    #[attr(dialect = "llvm.blocktag")]
    pub tag: Attribute<'a>,
}
