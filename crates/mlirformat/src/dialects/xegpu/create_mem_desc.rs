use super::*;

/// Create a memory descriptor.
#[mlir::op(
    "xegpu.create_mem_desc",
    format = "$source prop-dict attr-dict `` `:` type($source) `->` qualified(type($mem_desc))",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, AnyTypeOf<XeGPU_SlmMemRef>(source), CreateMemDesc(source, mem_desc))
)]
pub struct CreateMemDescOp {
    pub source: ValueId,
    pub mem_desc: Type<'static>,
}
