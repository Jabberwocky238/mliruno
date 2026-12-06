//! `#[mlir::op]` 代码生成的冒烟测试：一个与 `arith.addi` 同形状的 op、一个带枚举与推导结果类型的 op。

use mlircontext::{Attribute, Context, Traits, Type, ValueId};
use mlirformat::{mlir, Dialect, Dialects, OpTable};

#[mlir::op("t.addi", format = "$lhs `,` $rhs (`overflow` `` $overflowFlags^)? attr-dict `:` type($result)", results(result), traits(IsCommutative, SameOperandsAndResultType))]
pub struct AddI {
    #[slot(result)]
    pub lhs: ValueId,
    #[slot(result)]
    pub rhs: ValueId,
    #[attr(name = "overflowFlags", dialect = "t.overflow", default = "<none>")]
    pub overflow_flags: Option<Attribute<'static>>,
    pub result: Type<'static>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, mlir::Cases)]
#[allow(non_camel_case_types)]
pub enum Pred {
    eq,
    ne,
    slt,
}

#[mlir::op("t.cmpi", format = "$predicate `,` $lhs `,` $rhs attr-dict `:` type($lhs)", results(result))]
pub struct CmpI {
    pub predicate: Pred,
    #[slot(ty)]
    pub lhs: ValueId,
    #[slot(ty)]
    pub rhs: ValueId,
    pub ty: Type<'static>,
    #[dtype(i1 = ty)]
    pub result: Type<'static>,
}

#[mlir::op("t.arg", format = "attr-dict `:` type($result)", results(result))]
pub struct Arg {
    pub result: Type<'static>,
}

#[mlir::op("t.ret", format = "attr-dict ($operands^ `:` type($operands))?")]
pub struct Ret {
    #[slot(types)]
    pub operands: Vec<ValueId>,
    pub types: Vec<Type<'static>>,
}

#[derive(Default)]
struct T {
    ops: OpTable,
}

impl Dialect for T {
    const NAMESPACE: &str = "t";

    fn ops(&self) -> &OpTable {
        &self.ops
    }

    fn ops_mut(&mut self) -> &mut OpTable {
        &mut self.ops
    }
}

fn dialects() -> Dialects {
    let mut t = T::default();
    t.register_op::<AddI>();
    t.register_op::<CmpI>();
    t.register_op::<Arg>();
    t.register_op::<Ret>();
    let mut d = Dialects::new();
    d.add(t);
    d
}

fn round_trip(custom: &str, generic: &str) {
    let (d, ctx) = (dialects(), Context::new());
    let ir = mlirformat::parse(&d, &ctx, custom, &moremath::ThreadSingle).unwrap_or_else(|e| panic!("parse custom: {e}"));
    assert_eq!(mlirformat::print(&d, &ctx, &ir, false, &moremath::ThreadSingle), custom);
    assert_eq!(mlirformat::print(&d, &ctx, &ir, true, &moremath::ThreadSingle), generic);
    let ir = mlirformat::parse(&d, &ctx, generic, &moremath::ThreadSingle).unwrap_or_else(|e| panic!("parse generic: {e}"));
    assert_eq!(mlirformat::print(&d, &ctx, &ir, false, &moremath::ThreadSingle), custom);
}

#[test]
fn addi() {
    round_trip(
        "%0 = t.arg : i32\n%1 = t.addi %0, %0 : i32\n%2 = t.addi %0, %1 overflow<nsw> {foo} : i32\nt.ret %2 : i32\n",
        "%0 = \"t.arg\"() : () -> i32\n%1 = \"t.addi\"(%0, %0) <{overflowFlags = #t.overflow<none>}> : (i32, i32) -> i32\n%2 = \"t.addi\"(%0, %1) <{overflowFlags = #t.overflow<nsw>}> {foo} : (i32, i32) -> i32\n\"t.ret\"(%2) : (i32) -> ()\n",
    );
}

#[test]
fn cmpi() {
    round_trip(
        "%0 = t.arg : vector<4xi32>\n%1 = t.cmpi slt, %0, %0 : vector<4xi32>\nt.ret\n",
        "%0 = \"t.arg\"() : () -> vector<4xi32>\n%1 = \"t.cmpi\"(%0, %0) <{predicate = 2 : i64}> : (vector<4xi32>, vector<4xi32>) -> vector<4xi1>\n\"t.ret\"() : () -> ()\n",
    );
}

#[test]
fn traits_bitmap() {
    let d = dialects();
    let mut ctx = Context::new();
    d.declare_traits(&mut ctx);
    let ir = mlirformat::parse(&d, &ctx, "%0 = t.arg : i32\n%1 = t.addi %0, %0 : i32\n", &moremath::ThreadSingle).unwrap();
    let ops: Vec<_> = ir.block_ops(ir.top()).collect();
    assert!(!ctx.has_trait(ir.op(ops[0]), Traits::IS_COMMUTATIVE));
    assert!(ctx.has_trait(ir.op(ops[1]), Traits::IS_COMMUTATIVE));
    assert!(ctx.has_trait(ir.op(ops[1]), Traits::SAME_OPERANDS_AND_RESULT_TYPE));
    assert!(!ctx.has_trait(ir.op(ops[1]), Traits::IS_TERMINATOR));
}
