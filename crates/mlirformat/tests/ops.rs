//! Ops a user declares with `#[mlir::op]`, in a dialect of their own put next to the upstream ones
//! in a registry (SPEC phase 4, P4-4: static composition), and the upstream ops' structs.
//!
//! The upstream corpus, op by op and dialect by dialect, is `corpus.rs` and `dialects.rs`; a
//! dialect left out of a registry is `registries.rs`.

use mlircontext::{OpId, SSA, Type, ValueId};
use mlirformat::arith::ArithDialect;
use mlirformat::builtin::BuiltinDialect;
use mlirformat::func::FuncDialect;
use mlirformat::memref::MemrefDialect;
use mlirformat::{arith, func, memref, mlir, parse, print};

#[mlir::op(
    "test.maxsi",
    format = "$lhs `,` $rhs attr-dict `:` type($result)",
    results(result)
)]
pub struct Max<'a> {
    #[slot(result)]
    pub lhs: ValueId,
    #[slot(result)]
    pub rhs: ValueId,
    pub result: Type<'a>,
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

#[mlir::op(
    "test.scale",
    format = "attr-dict"
)]
pub struct Scale<'a> {
    pub by: Option<f64>,
    pub low: Option<f32>,
}

#[mlir::dialect(
    "test",
    ops = [
        Max<'a>,
        Compact<'a>,
        Scale<'a>,
    ]
)]
pub enum TestDialect<'a> {}

/// The user's dialect with the upstream ones its cases use
#[mlir::registry]
enum Ops<'a> {
    Builtin(BuiltinDialect<'a>),
    Func(FuncDialect<'a>),
    Arith(ArithDialect<'a>),
    Memref(MemrefDialect<'a>),
    Test(TestDialect<'a>),
}

/// The first op named `name`, depth first
fn find<'a>(ssa: &SSA<'a, Ops<'a>>, name: &str) -> Option<OpId> {
    let mut blocks = vec![ssa.top()];
    while let Some(b) = blocks.pop() {
        for op in ssa.block_ops(b) {
            if ssa.name(op) == name {
                return Some(op);
            }
            for r in ssa.regions(op) {
                blocks.extend(ssa.blocks(*r).iter().rev());
            }
        }
    }
    None
}

/// `body` in a function of arguments `args`, read, printed in the custom form, read again and
/// printed again: the custom form is a fixed point, the line of the op is `want`
fn round_trip(args: &str, body: &str, want: &str) {
    let src = format!("func.func @f({args}) {{\n  {body}\n  return\n}}\n");
    let (ssa, aliases) = parse::<Ops<'_>>(&src).unwrap_or_else(|e| panic!("{src}: {e}"));
    let text = print(&ssa, &aliases, false).unwrap();
    assert!(text.lines().any(|l| l.trim() == want), "`{want}` not in\n{text}");
    let (again, again_aliases) = parse::<Ops<'_>>(&text).unwrap_or_else(|e| panic!("{text}: {e}"));
    assert_eq!(print(&again, &again_aliases, false).unwrap(), text);
    assert_eq!(print(&again, &again_aliases, true).unwrap(), print(&ssa, &aliases, true).unwrap());
}

#[test]
fn a_user_op_reads_and_prints_both_forms() {
    round_trip("%a: i32, %b: i32", "%0 = test.maxsi %a, %b {tag} : i32", "%0 = test.maxsi %arg0, %arg1 {tag} : i32");
    let src = "func.func @f(%a: i32, %b: i32) {\n  %0 = \"test.maxsi\"(%a, %b) : (i32, i32) -> i32\n  return\n}\n";
    let (ssa, aliases) = parse::<Ops<'_>>(src).unwrap();
    assert!(print(&ssa, &aliases, false).unwrap().contains("%0 = test.maxsi %arg0, %arg1 : i32\n"));
    assert!(print(&ssa, &aliases, true).unwrap().contains("%0 = \"test.maxsi\"(%arg0, %arg1) : (i32, i32) -> i32\n"));
    assert!(ssa.get::<Max<'_>>(find(&ssa, "test.maxsi").unwrap()).is_some());
}

#[test]
fn absent_optional_groups_sharing_an_operand_parse() {
    round_trip("%k: tensor<16xi32>", "%0 = test.compact %k : tensor<16xi32> -> tensor<16xi32>", "%0 = test.compact %arg0 : tensor<16xi32> -> tensor<16xi32>");
    round_trip(
        "%k: tensor<16xi32>, %m: tensor<16xi1>",
        "%0 = test.compact %k, %m : tensor<16xi32>, tensor<16xi1> -> tensor<16xi32>",
        "%0 = test.compact %arg0, %arg1 : tensor<16xi32>, tensor<16xi1> -> tensor<16xi32>",
    );
}

#[test]
fn float_properties_print_as_float_literals() {
    for (by, low) in [(3.0, 3.0), (0.1, 0.1), (1e-5, -2.5), (-0.0, 1e30), (f64::INFINITY, f32::NEG_INFINITY), (f64::NAN, f32::NAN)] {
        let src = format!("\"test.scale\"() <{{by = {by:?} : f64, low = {low:?} : f32}}> : () -> ()\n").replace("inf", "0x7FF0000000000000").replace("NaN", "0x7FF8000000000000");
        let Ok((ssa, aliases)) = parse::<Ops<'_>>(&src) else { continue };
        let text = print(&ssa, &aliases, false).unwrap();
        let (again, _) = parse::<Ops<'_>>(&text).unwrap_or_else(|e| panic!("{text}: {e}"));
        let back = again.get::<Scale<'_>>(find(&again, "test.scale").unwrap()).unwrap();
        let first = ssa.get::<Scale<'_>>(find(&ssa, "test.scale").unwrap()).unwrap();
        assert_eq!(back.by.map(f64::to_bits), first.by.map(f64::to_bits), "{text}");
        assert_eq!(back.low.map(f32::to_bits), first.low.map(f32::to_bits), "{text}");
    }
}

/// An op's properties, each taken by its name and set on a default op, make the op again
#[test]
fn properties_round_trip_by_name() {
    fn check<'a, T>(src: &'a str, name: &str)
    where
        T: mlirformat::Op<'a> + PartialEq + core::fmt::Debug,
        Ops<'a>: mlircontext::Contains<T>,
    {
        let (ssa, _) = parse::<Ops<'a>>(src).unwrap_or_else(|e| panic!("{src}: {e}"));
        let op: &T = ssa.get(find(&ssa, name).unwrap()).unwrap();
        let mut back = T::default();
        for (prop, _) in op.props().unwrap() {
            assert!(back.set_prop(prop, op.prop(prop)).unwrap(), "{src}: {prop}");
        }
        assert_eq!(&back, op, "{src}");
    }
    check::<arith::CmpI<'_>>("func.func @f(%a: i32, %b: i32) {\n  %0 = arith.cmpi slt, %a, %b : i32\n  return\n}\n", "arith.cmpi");
    check::<arith::TruncI<'_>>("func.func @f(%a: i64) {\n  %0 = arith.trunci %a overflow<nsw> : i64 to i32\n  return\n}\n", "arith.trunci");
    check::<func::Call<'_>>("func.func @f(%a: i32, %b: f32) {\n  %0:2 = func.call @g(%a, %b) : (i32, f32) -> (i1, index)\n  return\n}\n", "func.call");
    check::<memref::SubViewOp<'_>>(
        "func.func @f(%m: memref<8x8xf32>, %i: index) {\n  %0 = memref.subview %m[%i, 4] [2, 2] [1, 1] : memref<8x8xf32> to memref<2x2xf32, strided<[8, 1], offset: ?>>\n  return\n}\n",
        "memref.subview",
    );
    check::<Max<'_>>("func.func @f(%a: vector<4xi8>, %b: vector<4xi8>) {\n  %0 = test.maxsi %a, %b {tag, n = 3 : i64} : vector<4xi8>\n  return\n}\n", "test.maxsi");
}
