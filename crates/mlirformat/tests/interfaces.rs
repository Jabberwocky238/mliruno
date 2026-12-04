//! An op struct implements a generated interface trait over a context of its user's, records so
//! with `implement!`, and is seen as the interface through `dyn Op`

use mlirformat::interfaces::control_flow_interfaces::BranchOpInterface;
use mlirformat::interfaces::types::SuccessorOperands;
use mlirformat::interfaces::{Context, Implementations};
use mlirformat::{Attribute, BlockId, MlirOpt, Op, OpId, Type, ValueId, cf, implement};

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

impl<'a> BranchOpInterface<'a, Test> for cf::Br<'a> {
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

#[test]
fn br_is_seen_as_a_branch() {
    use cf::Br;
    let mut reg = Implementations::new();
    implement!(reg, Test, Br: BranchOpInterface);

    let opt = MlirOpt::upstream();
    let m = opt.parse_op(&[], "cf.br ^bb1(%a, %b : i32, i32)", &moremath::ThreadSingle).unwrap();
    let op: Box<dyn Op<'_> + '_> = opt.build(m.first_op().unwrap().clone()).unwrap_or_else(|_| panic!("no struct"));
    let br = reg.cast::<dyn BranchOpInterface<'static, Test>>(&*op).expect("cf.br is a branch");
    assert_eq!(br.get_successor_operands(&5, OpId::at(0, 0), 0).operands, 0..2);
    assert!(br.get_successor_for_operands(&0, OpId::at(0, 0), &[]).is_some());
    assert!(br.are_types_compatible(&0, OpId::at(0, 0), Type::I1, Type::I1));
    assert!(reg.implements::<dyn BranchOpInterface<'static, Test>>(op.type_key()));

    let other = opt.build(opt.parse_op(&[], "cf.cond_br %c, ^bb1, ^bb2", &moremath::ThreadSingle).unwrap().first_op().unwrap().clone()).unwrap_or_else(|_| panic!("no struct"));
    assert!(reg.cast::<dyn BranchOpInterface<'static, Test>>(&*other).is_none());
}
