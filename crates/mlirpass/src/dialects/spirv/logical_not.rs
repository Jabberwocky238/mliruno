//! the spirv op of `logical_not.rs` in mlirformat: its fold (upstream `LogicalNotOp::fold`, in `_canonicalize.rs` with the other spirv ops'); its canonicalization patterns (upstream `SPIRVCanonicalization.cpp`)

use mlircontext::{Contains, OpId, SSA};
use mlirformat::spirv;

use super::_canonicalize::*;
use crate::rewrite::{Canonicalize, Fold, FoldResult, Operands, Pattern, Rewriter};

impl<'a, O: SpirvRegistry<'a>> Fold<'a, O> for spirv::LogicalNotOp<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, c: Operands<'_, 'a>) -> FoldResult<'a> {
        Folder { b: ssa, op, c }.fold(SpirvFold::LogicalNot)
    }
}

impl<'a, O: SpirvRegistry<'a>> Canonicalize<'a, O> for spirv::LogicalNotOp<'a> {
    type Patterns = (ConvertLogicalNotOfIEqual, (ConvertLogicalNotOfINotEqual, (ConvertLogicalNotOfLogicalEqual, (ConvertLogicalNotOfLogicalNotEqual, ()))));
}

// ---- canonicalization patterns ----

/// `ConvertLogicalNotOfIEqual` (upstream's canonicalization pattern of the name)
pub struct ConvertLogicalNotOfIEqual;

impl<'a, O: SpirvRegistry<'a>> Pattern<'a, O> for ConvertLogicalNotOfIEqual {
    const NAME: &'static str = "ConvertLogicalNotOfIEqual";
    const BENEFIT: u16 = 2;

    fn matches(op: &O) -> bool {
        Contains::<spirv::LogicalNotOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        negate_compare(rw, op, Eq::IEqual, Eq::INotEqual)
    }
}

/// `ConvertLogicalNotOfINotEqual` (upstream's canonicalization pattern of the name)
pub struct ConvertLogicalNotOfINotEqual;

impl<'a, O: SpirvRegistry<'a>> Pattern<'a, O> for ConvertLogicalNotOfINotEqual {
    const NAME: &'static str = "ConvertLogicalNotOfINotEqual";
    const BENEFIT: u16 = 2;

    fn matches(op: &O) -> bool {
        Contains::<spirv::LogicalNotOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        negate_compare(rw, op, Eq::INotEqual, Eq::IEqual)
    }
}

/// `ConvertLogicalNotOfLogicalEqual` (upstream's canonicalization pattern of the name)
pub struct ConvertLogicalNotOfLogicalEqual;

impl<'a, O: SpirvRegistry<'a>> Pattern<'a, O> for ConvertLogicalNotOfLogicalEqual {
    const NAME: &'static str = "ConvertLogicalNotOfLogicalEqual";
    const BENEFIT: u16 = 2;

    fn matches(op: &O) -> bool {
        Contains::<spirv::LogicalNotOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        negate_compare(rw, op, Eq::LogicalEqual, Eq::LogicalNotEqual)
    }
}

/// `ConvertLogicalNotOfLogicalNotEqual` (upstream's canonicalization pattern of the name)
pub struct ConvertLogicalNotOfLogicalNotEqual;

impl<'a, O: SpirvRegistry<'a>> Pattern<'a, O> for ConvertLogicalNotOfLogicalNotEqual {
    const NAME: &'static str = "ConvertLogicalNotOfLogicalNotEqual";
    const BENEFIT: u16 = 2;

    fn matches(op: &O) -> bool {
        Contains::<spirv::LogicalNotOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        negate_compare(rw, op, Eq::LogicalNotEqual, Eq::LogicalEqual)
    }
}
