//! mlirpass's side of MLIR 23.1.5's `llvm` dialect: the folds of its ops (one file each, sharing
//! `_fold.rs`) and how it makes constants

use mlircontext::Contains;
use mlirformat::llvm::{ExtractValueOp, ICmpOp, AddressOfOp, UndefOp, PoisonOp, ZeroOp, MetadataAsValueOp, ConstantOp, BitcastOp, AddrSpaceCastOp, ZExtOp, ShlOp, OrOp, GEPOp, ShuffleVectorOp};

use crate::rewrite::DialectRewrites;

mod _fold;
mod _inline;
mod _slots;
pub(crate) use _slots::{subelement_index_map, type_at_index};
mod addrspacecast;
mod bitcast;
mod extractvalue;
mod getelementptr;
mod icmp;
mod mlir_addressof;
mod mlir_constant;
mod mlir_metadata_as_value;
mod mlir_poison;
mod mlir_undef;
mod mlir_zero;
mod r#or;
mod shl;
mod shufflevector;
mod zext;

pub use _fold::LlvmConstants;

impl<'a, O: _inline::LlvmInlineRegistry<'a> + Contains<ExtractValueOp<'a>> + Contains<ICmpOp<'a>> + Contains<AddressOfOp<'a>> + Contains<UndefOp<'a>> + Contains<PoisonOp<'a>> + Contains<ZeroOp<'a>> + Contains<MetadataAsValueOp<'a>> + Contains<ConstantOp<'a>> + Contains<BitcastOp<'a>> + Contains<AddrSpaceCastOp<'a>> + Contains<ZExtOp<'a>> + Contains<ShlOp<'a>> + Contains<OrOp<'a>> + Contains<GEPOp<'a>> + Contains<ShuffleVectorOp<'a>>> DialectRewrites<'a, O> for mlirformat::llvm::LlvmDialect<'a> {
    type Folds = (ExtractValueOp<'a>, (ICmpOp<'a>, (AddressOfOp<'a>, (UndefOp<'a>, (PoisonOp<'a>, (ZeroOp<'a>, (MetadataAsValueOp<'a>, (ConstantOp<'a>, (BitcastOp<'a>, (AddrSpaceCastOp<'a>, (ZExtOp<'a>, (ShlOp<'a>, (OrOp<'a>, (GEPOp<'a>, (ShuffleVectorOp<'a>, ())))))))))))))));
    type Canonicalizations = ();
    type Constants = LlvmConstants;

    // upstream `LLVMInlinerInterface` (`_inline.rs`)

    fn is_legal_to_inline_call(ssa: &mlircontext::SSA<'a, O>, call: mlircontext::OpId, callable: mlircontext::OpId, _: bool) -> bool {
        _inline::legal_call(ssa, call, callable)
    }

    fn is_legal_to_inline_region(_: &mlircontext::SSA<'a, O>, _: mlircontext::RegionId, _: mlircontext::RegionId, _: bool) -> bool {
        true
    }

    fn is_legal_to_inline_op(ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId, _: mlircontext::RegionId, _: bool) -> bool {
        _inline::legal_op(ssa, op)
    }

    fn handle_terminator_block(rw: &mut crate::rewrite::Rewriter<'_, 'a, O>, op: mlircontext::OpId, new_dest: mlircontext::BlockId) {
        _inline::terminator_block(rw, op, new_dest);
    }

    fn handle_terminator_values(rw: &mut crate::rewrite::Rewriter<'_, 'a, O>, op: mlircontext::OpId, values: &[mlircontext::ValueId]) {
        _inline::terminator_values(rw, op, values);
    }

    fn handle_argument(rw: &mut crate::rewrite::Rewriter<'_, 'a, O>, call: mlircontext::OpId, callable: mlircontext::OpId, value: mlircontext::ValueId, attrs: Option<&mlircontext::Attribute<'a>>) -> mlircontext::ValueId {
        _inline::argument(rw, call, callable, value, attrs)
    }

    fn process_inlined_call_blocks(rw: &mut crate::rewrite::Rewriter<'_, 'a, O>, call: mlircontext::OpId, blocks: &[mlircontext::BlockId]) {
        _inline::inlined_allocas(rw, call, blocks);
    }

    fn allow_single_block_optimization(ssa: &mlircontext::SSA<'a, O>, _: mlircontext::RegionId, blocks: &[mlircontext::BlockId]) -> bool {
        _inline::single_block(ssa, blocks)
    }
}

// The dialect's ops of mlirpass's interfaces (`_slots.rs`)
mlirpass::interfaces!(mlirformat::llvm::LlvmDialect {
    PromotableAllocationOpInterface(AllocaOp),
    PromotableMemOpInterface(LoadOp, StoreOp, MemsetOp, MemsetInlineOp, MemcpyOp, MemcpyInlineOp, MemmoveOp),
    PromotableOpInterface(BitcastOp, AddrSpaceCastOp, LaunderInvariantGroupOp, StripInvariantGroupOp, GEPOp, LifetimeStartOp, LifetimeEndOp, InvariantStartOp, InvariantEndOp, DbgDeclareOp, DbgValueOp),
    DestructurableAllocationOpInterface(AllocaOp),
    SafeMemorySlotAccessOpInterface(LoadOp, StoreOp, GEPOp, MemsetOp, MemsetInlineOp, MemcpyOp, MemcpyInlineOp, MemmoveOp),
    DestructurableAccessorOpInterface(LoadOp, StoreOp, GEPOp, MemsetOp, MemsetInlineOp, MemcpyOp, MemcpyInlineOp, MemmoveOp)
});
