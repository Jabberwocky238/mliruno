//! An op is seen as an interface through `OpInterface::as_interface` alone ([`mlirformat::cast`]):
//! an op struct offers what `#[mlir::op(.., interfaces(..))]` names (or what its hand-written
//! `impl OpInterface` offers), and every other op is `None` for it, an interface this test
//! defines too.

use mlirformat::{mlir, BranchOpInterface, Context, Interface, OpInterface, SuccessorOperands, Want};
use mlirformat::{cast, implements, MlirOpt, Op};
use mlircontext::{Attribute, BlockId, OpId, Type, ValueId};

/// A context of the test's: what the methods see is the number of the successor operands
enum Test {}

impl Context for Test {
    type Ir<'a> = usize;
    type Builder<'r, 'a: 'r> = ();
    type DataLayout = ();
    type Patterns = ();
    type ConversionPatterns<'a> = ();
    type TypeConverter<'a> = ();
    type ConversionTarget<'a> = ();
}

/// An interface of the test's own, no upstream op implements
trait Named<'a>: OpInterface<'a> {
    fn label(&self) -> &'static str;
}

impl Interface for dyn Named<'static> {
    type Dyn<'a> = dyn Named<'a> + 'a;
}

/// A branch of the test's, offering two interfaces through `interfaces(..)`
#[mlir::op(
    "itest.br",
    format = "$dest (`(` $dest_operands^ `:` type($dest_operands) `)`)? attr-dict",
    interfaces(
        BranchOpInterface<Test>,
        Named
    )
)]
pub struct Br<'a> {
    #[successor]
    pub dest: BlockId,
    #[slot(dest_types)]
    pub dest_operands: Vec<ValueId>,
    pub dest_types: Vec<Type<'a>>,
}

impl<'a> BranchOpInterface<'a, Test> for Br<'a> {
    fn get_successor_operands(&self, cx: &usize, _: OpId, _: u32) -> SuccessorOperands<'a> {
        SuccessorOperands { produced: 0, operands: 0..*cx.min(&self.dest_operands.len()), group: 0, split: None }
    }

    fn get_successor_block_argument(&self, _: &usize, _: OpId, _: u32) -> Option<ValueId> {
        None
    }

    fn get_successor_for_operands(&self, _: &usize, _: OpId, _: &[Option<Attribute<'a>>]) -> Option<BlockId> {
        Some(self.dest)
    }

    fn are_types_compatible(&self, _: &usize, _: OpId, lhs: Type<'a>, rhs: Type<'a>) -> bool {
        lhs == rhs
    }
}

impl<'a> Named<'a> for Br<'a> {
    fn label(&self) -> &'static str {
        "br"
    }
}

/// An op whose file writes its `impl OpInterface` by hand
#[mlir::op(
    "itest.nop",
    format = "attr-dict",
    interfaces(hand)
)]
pub struct Nop<'a> {}

impl<'a> OpInterface<'a> for Nop<'a> {
    fn as_interface<'s>(&'s self, want: &mut Want<'_, 's, 'a>) {
        want.offer::<dyn Named<'static>>(|| self as &dyn Named<'a>);
    }
}

impl<'a> Named<'a> for Nop<'a> {
    fn label(&self) -> &'static str {
        "nop"
    }
}

/// An op of no interface: `as_interface` is the default
#[mlir::op(
    "itest.plain",
    format = "attr-dict"
)]
pub struct Plain<'a> {}

#[test]
fn offered_interfaces_are_seen() {
    let br = Br { dest: BlockId::at(0, 1), ..Default::default() };
    let op: &dyn Op<'_> = &br;
    let b = cast::<dyn BranchOpInterface<'static, Test>>(op).expect("itest.br is a branch");
    assert_eq!(b.get_successor_operands(&5, OpId::at(0, 0), 0).operands, 0..0);
    assert_eq!(b.get_successor_for_operands(&0, OpId::at(0, 0), &[]), Some(BlockId::at(0, 1)));
    assert!(b.are_types_compatible(&0, OpId::at(0, 0), Type::I1, Type::I1));
    assert_eq!(cast::<dyn Named<'static>>(op).map(|n| n.label()), Some("br"));
}

#[test]
fn a_hand_written_impl_is_seen() {
    let nop = Nop::default();
    let op: &dyn Op<'_> = &nop;
    assert_eq!(cast::<dyn Named<'static>>(op).map(|n| n.label()), Some("nop"));
    assert!(!implements::<dyn BranchOpInterface<'static, Test>>(op));
}

#[test]
fn an_op_of_no_interface_is_none() {
    let plain = Plain::default();
    let op: &dyn Op<'_> = &plain;
    assert!(cast::<dyn Named<'static>>(op).is_none());
    assert!(cast::<dyn BranchOpInterface<'static, Test>>(op).is_none());
}

#[test]
fn upstream_ops_are_none_for_an_interface_they_do_not_offer() {
    let opt = MlirOpt::upstream();
    for src in ["cf.br ^bb1(%a, %b : i32, i32)", "cf.cond_br %c, ^bb1, ^bb2", "arith.addi %a, %b : i32"] {
        let m = opt.parse_op(&[], src, &moremath::ThreadSingle).unwrap();
        let op: Box<dyn Op<'_> + '_> = opt.build(m.first_op().unwrap().clone()).unwrap_or_else(|_| panic!("no struct for {src}"));
        assert!(cast::<dyn Named<'static>>(&*op).is_none(), "{src}");
        assert!(cast::<dyn BranchOpInterface<'static, Test>>(&*op).is_none(), "{src}");
    }
}
