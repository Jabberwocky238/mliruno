mod common;

use std::collections::BTreeMap;

use common::{Fixtures, Verdict};
use mlirformat::*;
use mlircontext::*;
use mlircontext::*;

#[test]
fn upstream_ops_match_mlir_opt() {
    let opt = MlirOpt::upstream();
    let (mut hits, mut declined, mut failures) = (BTreeMap::<String, usize>::new(), Vec::new(), Vec::new());
    let verdicts = Fixtures::map(|path, at, parent, visible, custom, aliases| Some((path.display().to_string(), at.op.name.to_string(), MlirOpt::new().print(at.op, Some(at.ir), aliases, &moremath::ThreadSingle).unwrap(), Fixtures::judge(&opt, at, parent, visible, custom, aliases))));
    for (path, name, text, verdict) in verdicts {
        match verdict {
            Verdict::Unknown => {}
            Verdict::Generic => declined.push(text),
            Verdict::Matched | Verdict::Reparsed => *hits.entry(name).or_default() += 1,
            Verdict::Mismatch(text) => failures.push(format!("{path}: `{text}` not in mlir-opt custom output")),
            Verdict::Broken(why) => failures.push(format!("{path}: {why}")),
        }
    }
    println!("checked: {hits:?}\n{} declined:\n{}", declined.len(), declined.join("\n"));
    assert!(failures.is_empty(), "{} failures:\n{}", failures.len(), failures.join("\n"));
    assert!(hits.len() > 20);
}

#[mlir::op(
    "arith.maxsi",
    format = "$lhs `,` $rhs attr-dict `:` type($result)",
    results(result)
)]
pub struct ArithMax<'a> {
    #[slot(result)]
    pub lhs: ValueId,
    #[slot(result)]
    pub rhs: ValueId,
    pub result: Type<'a>,
}

#[test]
fn user_op_converts_both_ways() {
    let mut opt = MlirOpt::new();
    opt.inject(ArithMax::template());
    let m = opt.parse_op(&[], "arith.maxsi %a, %b {tag} : i32", &moremath::ThreadSingle).unwrap();
    let max = ArithMax::try_from(m.first_op().unwrap()).unwrap();
    assert_eq!(opt.print(&Operation::try_from(&max).unwrap(), Some(&m.ir), &[], &moremath::ThreadSingle).unwrap(), "arith.maxsi %a, %b {tag} : i32");
    let op = Operation::try_from(&max).unwrap();
    assert_eq!(MlirOpt::new().print(&op, Some(&m.ir), &[], &moremath::ThreadSingle).unwrap(), r#""arith.maxsi"(%a, %b) {tag} : (i32, i32) -> i32"#);
    assert_eq!(ArithMax::try_from(&op).unwrap(), max);

    let m = opt.parse(r#"%0 = "arith.maxsi"(%a, %b) : (i32, i32) -> i32"#, &moremath::ThreadSingle).unwrap();
    assert_eq!(opt.print(&m, None, &[], &moremath::ThreadSingle).unwrap(), "%0 = arith.maxsi %a, %b : i32\n");
    assert_eq!(opt.eject("arith.maxsi").map(|t| t.name), Some("arith.maxsi"));
    assert_eq!(opt.print(&m, None, &[], &moremath::ThreadSingle).unwrap(), "%0 = \"arith.maxsi\"(%a, %b) : (i32, i32) -> i32\n");
}

#[mlir::op(
    "test.compact",
    format = "$input (`,` $mask^)? attr-dict `:` type($input) (`,` type($mask)^)? `->` type($result)",
    results(result)
)]
pub struct Compact<'a> {
    #[slot(input_ty)]
    pub input: ValueId,
    #[slot(mask_ty)]
    pub mask: Vec<ValueId>,
    pub input_ty: Type<'a>,
    pub mask_ty: Vec<Type<'a>>,
    pub result: Type<'a>,
}

#[test]
fn absent_optional_groups_sharing_an_operand_parse() {
    let mut opt = MlirOpt::new();
    opt.inject(Compact::template());
    for text in ["test.compact %k : tensor<16xi32> -> tensor<16xi32>", "test.compact %k, %m : tensor<16xi32>, tensor<16xi1> -> tensor<16xi32>"] {
        let m = opt.parse_op(&[], text, &moremath::ThreadSingle).unwrap_or_else(|e| panic!("{text}: {e}"));
        let op = Compact::try_from(m.first_op().unwrap()).unwrap();
        assert_eq!(opt.print(&Operation::try_from(&op).unwrap(), Some(&m.ir), &[], &moremath::ThreadSingle).unwrap(), text);
        assert_eq!(Compact::try_from(&Operation::try_from(&op).unwrap()).unwrap(), op);
    }
}

#[test]
fn dialects_register_and_unregister() {
    let mut opt = MlirOpt::upstream();
    let src = "%0 = arith.addi %a, %b overflow<nsw> : i64";
    let m = opt.parse_op(&[], src, &moremath::ThreadSingle).unwrap();
    assert_eq!(m.to_string(), "%0 = \"arith.addi\"(%a, %b) <{overflowFlags = #arith.overflow<nsw>}> : (i64, i64) -> i64\n");
    assert!(arith::AddI::try_from(m.first_op().unwrap()).is_ok());
    assert!(opt.unregister("arith"));
    assert!(opt.parse_op(&[], src, &moremath::ThreadSingle).is_err_and(|e| e.msg == "unregistered op `arith.addi`"));
    assert!(opt.namespaces().all(|ns| ns != "arith"));
}

#[test]
fn ops_round_trip_through_serde() {
    let mut opt = MlirOpt::upstream();
    opt.inject(ArithMax::template());
    macro_rules! round_trip {
        ($($ty:ty: $src:literal),* $(,)?) => {$({
            let m = opt.parse_op(&[], $src, &moremath::ThreadSingle).unwrap();
            let op = <$ty>::try_from(m.first_op().unwrap()).unwrap();
            assert_eq!(Content::of(&op).unwrap().to::<$ty>().unwrap(), op, "{}", $src);
        })*};
    }
    round_trip! {
        arith::CmpI: "arith.cmpi slt, %a, %b : i32",
        arith::Constant: "arith.constant {tag} dense<[1, 2]> : tensor<2xi32>",
        arith::TruncI: "arith.trunci %a overflow<nsw> : i64 to i32 loc(\"x.mlir\":1:2)",
        arith::TruncI: "arith.trunci %a : i64 to i32",
        func::Call: "func.call @f(%a, %b) : (i32, f32) -> (i1, index)",
        memref::SubViewOp: "memref.subview %m[%i, 4] [2, 2] [1, 1] : memref<8x8xf32> to memref<2x2xf32, strided<[8, 1], offset: ?>>",
        ArithMax: "arith.maxsi %a, %b {tag, n = 3 : i64} : vector<4xi8>",
    }
}

#[mlir::op(
    "test.scale",
    format = "attr-dict"
)]
pub struct Scale {
    pub by: Option<f64>,
    pub low: Option<f32>,
}

#[test]
fn float_properties_print_as_float_literals() {
    let mut opt = MlirOpt::new();
    opt.inject(Scale::template());
    for (by, low) in [(3.0, 3.0), (0.1, 0.1), (1e-5, -2.5), (-0.0, 1e30), (f64::INFINITY, f32::NEG_INFINITY), (f64::NAN, f32::NAN)] {
        let op = Operation::try_from(&Scale::new(Some(by), Some(low))).unwrap();
        let text = opt.print(&op, Some(&Ir::default()), &[], &moremath::ThreadSingle).unwrap();
        let m = opt.parse_op(&[], &text, &moremath::ThreadSingle).unwrap_or_else(|e| panic!("{text}: {e}"));
        let back = Scale::try_from(m.first_op().unwrap()).unwrap();
        assert_eq!(back.by.map(f64::to_bits), Some(by.to_bits()), "{text}");
        assert_eq!(back.low.map(f32::to_bits), Some(low.to_bits()), "{text}");
    }
}
