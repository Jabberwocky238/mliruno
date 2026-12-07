//! `#[mlir::op]` 代码生成的冒烟测试：一个与 `arith.addi` 同形状的 op、一个带枚举与推导结果类型的 op、
//! 一个寄存器 op（`#[dtype(reg = ..)]` operand、`#[dtype]` 寄存器结果）、一个带条件隐式寄存器 operand 的 op
//! （`#[dtype(reg = .., when = ..)]`）。

use mlircontext::{Attribute, Context, Traits, Type, ValueId};
use crate::dialects::aarch64::{Gpr, Nzcv};
use crate::{mlir, Dialect, Dialects, OpTable};

#[mlir::op(
    "t.addi",
    format = "$lhs `,` $rhs (`overflow` `` $overflowFlags^)? attr-dict `:` type($result)",
    traits(IsCommutative, SameOperandsAndResultType)
)]
pub struct AddI {
    pub lhs: ValueId,
    pub rhs: ValueId,
    #[name = "overflowFlags"]
    #[attr(dialect = "t.overflow", default = "<none>")]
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

#[mlir::op(
    "t.cmpi",
    format = "$predicate `,` $lhs `,` $rhs attr-dict `:` type($lhs)",
    traits(AllTypesMatch(lhs, rhs))
)]
pub struct CmpI {
    pub predicate: Pred,
    pub lhs: ValueId,
    pub rhs: ValueId,
    #[dtype(i1 = lhs)]
    pub result: Type<'static>,
}

#[mlir::op(
    "t.arg",
    format = "attr-dict `:` type($result)"
)]
pub struct Arg {
    pub result: Type<'static>,
}

#[mlir::op(
    "t.ret",
    format = "attr-dict ($operands^ `:` type($operands))?"
)]
pub struct Ret {
    pub operands: Vec<ValueId>,
}

#[mlir::op(
    "t.madd",
    format = "$rn `,` $rm attr-dict `:` type($rn) `,` type($rm) `->` type($rd)"
)]
pub struct Madd {
    #[dtype(reg = Gpr)]
    pub rn: ValueId,
    #[dtype(reg = Gpr)]
    pub rm: ValueId,
    #[dtype]
    pub rd: Gpr,
}

/// `dynamic` 为真时隐式读 `flags`（同 riscv 浮点 op 的 `rm = dyn` 隐式读 `frm`）
#[mlir::op(
    "t.fsel",
    format = "$rn (`dyn` $dynamic^)? (`implicit` `(` $flags^ `)`)? attr-dict `:` type($rn) (`,` type($flags)^)? `->` type($rd)"
)]
pub struct Fsel {
    #[dtype(reg = Gpr)]
    pub rn: ValueId,
    pub dynamic: bool,
    #[dtype(reg = Nzcv, when = dynamic)]
    pub flags: Option<ValueId>,
    #[dtype]
    pub rd: Gpr,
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
    t.register_op::<Madd>();
    t.register_op::<Fsel>();
    let mut d = Dialects::new();
    d.add(t);
    d
}

fn round_trip(custom: &str, generic: &str) {
    let (d, ctx) = (dialects(), Context::new());
    let ir = d.parse(&ctx, custom, &moremath::ThreadSingle).unwrap_or_else(|e| panic!("parse custom: {e}"));
    assert_eq!(d.print(&ctx, &ir, false, &moremath::ThreadSingle), custom);
    assert_eq!(d.print(&ctx, &ir, true, &moremath::ThreadSingle), generic);
    let ir = d.parse(&ctx, generic, &moremath::ThreadSingle).unwrap_or_else(|e| panic!("parse generic: {e}"));
    assert_eq!(d.print(&ctx, &ir, false, &moremath::ThreadSingle), custom);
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
fn register_op() {
    round_trip(
        "%0 = t.arg : !aarch64.x<0>\n%1 = t.madd %0, %0 : !aarch64.x<0>, !aarch64.x<0> -> !aarch64.x<2>\nt.ret %1 : !aarch64.x<2>\n",
        "%0 = \"t.arg\"() : () -> !aarch64.x<0>\n%1 = \"t.madd\"(%0, %0) : (!aarch64.x<0>, !aarch64.x<0>) -> !aarch64.x<2>\n\"t.ret\"(%1) : (!aarch64.x<2>) -> ()\n",
    );
}

#[test]
fn traits_bitmap() {
    let d = dialects();
    let mut ctx = Context::new();
    d.declare_traits(&mut ctx);
    let ir = d.parse(&ctx, "%0 = t.arg : i32\n%1 = t.addi %0, %0 : i32\n", &moremath::ThreadSingle).unwrap();
    let ops: Vec<_> = ir.block(ir.top()).ops().collect();
    assert!(!ctx.has_trait(ir.op(ops[0]).data(), Traits::IS_COMMUTATIVE));
    assert!(ctx.has_trait(ir.op(ops[1]).data(), Traits::IS_COMMUTATIVE));
    assert!(ctx.has_trait(ir.op(ops[1]).data(), Traits::SAME_OPERANDS_AND_RESULT_TYPE));
    assert!(!ctx.has_trait(ir.op(ops[1]).data(), Traits::IS_TERMINATOR));
}

#[test]
fn conditional_implicit_operand() {
    round_trip(
        "%0 = t.arg : !aarch64.x<0>\n%1 = t.arg : !aarch64.nzcv\n%2 = t.fsel %0 dyn implicit(%1) : !aarch64.x<0>, !aarch64.nzcv -> !aarch64.x<2>\n%3 = t.fsel %0 : !aarch64.x<0> -> !aarch64.x<2>\nt.ret %2, %3 : !aarch64.x<2>, !aarch64.x<2>\n",
        "%0 = \"t.arg\"() : () -> !aarch64.x<0>\n%1 = \"t.arg\"() : () -> !aarch64.nzcv\n%2 = \"t.fsel\"(%0, %1) <{dynamic}> : (!aarch64.x<0>, !aarch64.nzcv) -> !aarch64.x<2>\n%3 = \"t.fsel\"(%0) : (!aarch64.x<0>) -> !aarch64.x<2>\n\"t.ret\"(%2, %3) : (!aarch64.x<2>, !aarch64.x<2>) -> ()\n",
    );
}

/// `Op::SLOTS`：每个字段一项、按字段次序；属性槽 `Option` 与单元属性可缺；`OPCODE` 缺省为 `None`
#[test]
fn slots() {
    use mlircontext::{Op, Slot, SlotArity, SlotRole};
    let s = <crate::dialects::cf::CondBr as Op<'_>>::SLOTS;
    let got: Vec<(SlotRole, &str, SlotArity)> = s.iter().map(|x| (x.role, x.name, x.arity)).collect();
    assert_eq!(
        got,
        [
            (SlotRole::Operand, "condition", SlotArity::One),
            (SlotRole::Prop, "branch_weights", SlotArity::Optional),
            (SlotRole::Successor, "trueDest", SlotArity::One),
            (SlotRole::Operand, "trueDestOperands", SlotArity::Variadic),
            (SlotRole::Successor, "falseDest", SlotArity::One),
            (SlotRole::Operand, "falseDestOperands", SlotArity::Variadic),
        ]
    );
    assert_eq!(s[1].dense, Some("i32"));
    assert_eq!(Slot::of(s, SlotRole::Operand).count(), 3);
    let f = <crate::dialects::scf::For as Op<'_>>::SLOTS;
    let unsigned = f.iter().find(|x| x.name == "unsignedCmp").expect("unsignedCmp");
    assert_eq!((unsigned.role, unsigned.arity, unsigned.rust), (SlotRole::Prop, SlotArity::Optional, "bool"));
    let results = f.iter().find(|x| x.role == SlotRole::Result).expect("results");
    assert_eq!((results.name, results.arity), ("results", SlotArity::Variadic));
    assert_eq!(<AddI as Op<'_>>::OPCODE, None);
}
