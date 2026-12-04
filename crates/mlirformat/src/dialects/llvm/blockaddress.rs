#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `llvm.blockaddress`: Creates a LLVM blockaddress ptr
///
/// Creates an SSA value containing a pointer to a basic block. The block
/// address information (function and block) is given by the `BlockAddressAttr`
/// attribute. This operation assumes an existing `llvm.blocktag` operation
/// identifying an existing MLIR block within a function. Example:
///
/// ```mlir
/// llvm.mlir.global private @g() : !llvm.ptr {
///   %0 = llvm.blockaddress <function = @fn, tag = <id = 0>> : !llvm.ptr
///   llvm.return %0 : !llvm.ptr
/// }
///
/// llvm.func @fn() {
///   llvm.br ^bb1
/// ^bb1:  // pred: ^bb0
///   llvm.blocktag <id = 0>
///   llvm.return
/// }
/// ```
#[mlir::op("llvm.blockaddress", format = "$block_addr attr-dict `:` qualified(type($res))", results(res), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, ConstantLike), effects())]
pub struct BlockAddressOp<'a> {
    #[attr(dialect = "llvm.blockaddress")]
    pub block_addr: Attribute<'a>,
    pub res: Type<'a>,
}
