#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Transfer control flow to address in `$addr`. A list of possible target
/// blocks in `$successors` can be provided and maybe used as a hint in LLVM:
///
/// ```mlir
/// ...
/// llvm.func @g(...
///   %dest = llvm.blockaddress <function = @g, tag = <id = 0>> : !llvm.ptr
///   llvm.indirectbr %dest : !llvm.ptr, [
///     ^head
///   ]
/// ^head:
///   llvm.blocktag <id = 0>
///   llvm.return %arg0 : i32
///   ...
/// ```
///
/// It also supports a list of operands that can be passed to a target block:
///
/// ```mlir
///   llvm.indirectbr %dest : !llvm.ptr, [
///     ^head(%arg0 : i32),
///     ^tail(%arg1, %arg0 : i32, i32)
///   ]
/// ^head(%r0 : i32):
///   llvm.return %r0 : i32
/// ^tail(%r1 : i32, %r2 : i32):
///   ...
/// ```
#[mlir::op("llvm.indirectbr", format = "$addr `:` type($addr) `,` custom<IndirectBrOpSucessors>(ref(type($addr)), $successors, $succOperands, type($succOperands)) attr-dict", traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, IsTerminator), effects(), ods("indbr_operand_segments" = C::DenseArray { elem: Elem::Int(32), order: None, min: None }))]
pub struct IndirectBrOp<'a> {
    #[slot(addr_ty)]
    pub addr: ValueId,
    #[slot(succ_operands_ty, name = "succOperands", groups = "indbr_operand_segments")]
    pub succ_operands: Vec<ValueId>,
    #[attr(dense = "i32")]
    pub indbr_operand_segments: Attribute<'a>,
    #[successor]
    pub successors: Vec<BlockId>,
    pub addr_ty: Type<'a>,
    pub succ_operands_ty: Vec<Type<'a>>,
}
