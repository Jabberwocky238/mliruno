//! An op struct through `dyn Op`: built from an `Operation`, its parts and attributes read and
//! changed, and back

use mlirformat::{MlirOpt, Op, Operation, arith, downcast, downcast_mut, downcast_ref, scf};
use mlircontext::{Attribute, Type};

fn built<'a>(opt: &MlirOpt, op: &Operation<'a>) -> Box<dyn Op<'a> + 'a> {
    opt.build(op.clone()).unwrap_or_else(|op| panic!("`{}` built no struct", op.name))
}

#[test]
fn cmpi_reads_and_sets_its_property() {
    let opt = MlirOpt::upstream();
    let m = opt.parse_op(&[], "%r = arith.cmpi slt, %a, %b {tag} : i32", &moremath::ThreadSingle).unwrap();
    let op = m.first_op().unwrap();
    let mut x = built(&opt, op);
    assert_eq!(x.name(), "arith.cmpi");
    assert!(x.is::<arith::CmpI>());
    assert!(downcast_ref::<arith::AddI>(&*x).is_none());

    let parts = x.parts();
    assert_eq!(parts.operands.len(), 2);
    assert_eq!(parts.operands().collect::<Vec<_>>(), op.operands);
    assert_eq!(parts.result_types().cloned().collect::<Vec<_>>(), [Type::I1]);
    assert_eq!(parts.attrs.len(), 1);
    drop(parts);

    let slt = x.attr("predicate").unwrap();
    assert_eq!(x.attr("tag"), Some(Attribute::Unit));
    let mut other = x.clone();
    assert!(x.eq_dyn(&*other));
    let sgt = built(&opt, opt.parse_op(&[], "%r = arith.cmpi sgt, %a, %b : i32", &moremath::ThreadSingle).unwrap().first_op().unwrap()).attr("predicate").unwrap();
    other.set_attr("predicate", Some(sgt.clone())).unwrap();
    assert_eq!(other.attr("predicate"), Some(sgt));
    assert_ne!(other.attr("predicate"), Some(slt));
    assert!(!x.eq_dyn(&*other));
    assert!(other.set_attr("predicate", None).is_err());

    x.set_attr("tag", None).unwrap();
    x.set_attr("note", Some(Attribute::str("hi"))).unwrap();
    assert_eq!(x.attr("tag"), None);
    assert_eq!(x.parts().attrs.len(), 1);

    let (a, b) = (op.operands[0], op.operands[1]);
    for v in x.parts_mut().operands() {
        *v = if *v == a { b } else { a };
    }
    assert_eq!(downcast_ref::<arith::CmpI>(&*x).map(|c| (c.lhs, c.rhs)), Some((b, a)));
    let back = x.to_operation().unwrap();
    assert_eq!((back.name.as_ref(), back.operands.clone()), ("arith.cmpi", vec![b, a]));
    assert!(downcast::<arith::CmpI>(x).is_ok());
}

#[test]
fn for_has_groups_of_its_fields() {
    let opt = MlirOpt::upstream();
    let text = "%r:2 = scf.for %i = %lo to %hi step %st iter_args(%x = %a, %y = %b) -> (f32, i32) {\n  scf.yield %x, %y : f32, i32\n}";
    let m = opt.parse_op(&[], text, &moremath::ThreadSingle).unwrap();
    let mut x = built(&opt, m.first_op().unwrap());
    let parts = x.parts();
    assert_eq!(parts.operands.iter().map(|g| g.len()).collect::<Vec<_>>(), [1, 1, 1, 2]);
    assert_eq!(parts.results.iter().map(|g| g.len()).collect::<Vec<_>>(), [2]);
    assert_eq!(parts.regions().count(), 1);
    assert!(parts.successors.is_empty());
    drop(parts);

    assert_eq!(x.attr("unsignedCmp"), None);
    x.set_attr("unsignedCmp", Some(Attribute::Unit)).unwrap();
    assert!(downcast_mut::<scf::For>(&mut *x).unwrap().unsigned_cmp);
    assert_eq!(x.attr("unsignedCmp"), Some(Attribute::Unit));
    x.set_attr("unsignedCmp", None).unwrap();
    assert!(!downcast_ref::<scf::For>(&*x).unwrap().unsigned_cmp);
}

#[test]
fn an_op_of_no_dialect_reads_as_an_error() {
    let opt = MlirOpt::upstream();
    let e = opt.parse_op(&[], "%r = \"my.thing\"(%a) : (i32) -> i32", &moremath::ThreadSingle).unwrap_err();
    assert_eq!(e.msg, "unregistered op `my.thing`");
}

#[test]
fn inherent_attributes_in_the_dictionary_are_properties() {
    let opt = MlirOpt::upstream();
    for text in ["%r = llvm.icmp \"slt\" %a, %b : i32", "%r = llvm.mlir.constant(3 : i32) : i32", "%r = arith.cmpi slt, %a, %b {tag} : i32"] {
        let m = opt.parse_op(&[], text, &moremath::ThreadSingle).unwrap();
        let mut op = m.first_op().unwrap().clone();
        let Some(Attribute::Dict(ps)) = op.properties.take() else { panic!("`{text}` has no properties") };
        op.attributes.extend(ps.iter().cloned());
        let x = built(&opt, &op);
        for p in ps.iter() {
            assert_eq!(x.attr(&p.name).as_ref(), p.value.as_ref(), "`{}` of `{text}`", p.name);
        }
    }
}

#[test]
fn a_variadic_result_of_a_fixed_type_takes_any_number() {
    let opt = MlirOpt::upstream();
    for text in [
        "%r = \"bufferization.dealloc\"(%m, %c) <{operandSegmentSizes = array<i32: 1, 1, 0>}> : (memref<2xi32>, i1) -> i1",
        "%r:3 = \"bufferization.dealloc\"(%m, %c, %a, %b, %d) <{operandSegmentSizes = array<i32: 1, 1, 3>}> : (memref<2xi32>, i1, memref<2xi32>, memref<2xi32>, memref<2xi32>) -> (i1, i1, i1)",
    ] {
        let m = opt.parse_op(&[], text, &moremath::ThreadSingle).unwrap();
        let x = built(&opt, m.first_op().unwrap());
        assert_eq!(x.name(), "bufferization.dealloc");
    }
}

#[test]
fn an_absent_optional_variadic_region_is_none() {
    let opt = MlirOpt::upstream();
    for text in [
        "%r = smt.forall [\"a\"] {\n^bb0(%x: !smt.int):\n  %e = smt.eq %x, %x : !smt.int\n  smt.yield %e : !smt.bool\n}",
        "%r = smt.forall {\n^bb0(%x: !smt.int):\n  %e = smt.eq %x, %x : !smt.int\n  smt.yield %e : !smt.bool\n} patterns {\n^bb0(%x: !smt.int):\n  smt.yield %x : !smt.int\n}",
    ] {
        let m = opt.parse(text, &moremath::ThreadSingle).unwrap_or_else(|e| panic!("`{text}`: {e}"));
        let shown = opt.print(&m, None, &[], &moremath::ThreadSingle).unwrap();
        assert!(shown.contains("smt.forall"), "{shown}");
    }
}
