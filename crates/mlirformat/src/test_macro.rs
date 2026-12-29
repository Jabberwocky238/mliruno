//! op / 方言宏与仿射宏的冒烟测试（crate 内：生成代码的 `::mlirformat` 路径靠根上的 `extern crate self as mlirformat` 解析）。
//!
//! - `#[mlir::op]` 代码生成的冒烟测试：一个与 `arith.addi` 同形状的 op、一个带枚举与推导结果类型的 op、
//!   一个寄存器 op（`#[dtype(reg = ..)]` operand、`#[dtype]` 寄存器结果）、一个带条件隐式寄存器 operand 的 op
//!   （`#[dtype(reg = .., when = ..)]`）。
//! - `AffineMap` / `AffineSet`：解析、打印、与属性互转。

use mlircontext::{Attr, AttrData, AttrTrait, Context, ControlFlowGraph, Op, OpId, Part, SlotArity, StaticSingleAssignment, Traits, Ty, ValueId};

use crate::dialects::aarch64::Gpr;
use crate::dialects::riscv::Gpr as RvGpr;
use crate::{AffineMap, AffineSet, Dialect, Dialects, Printer, PropValue, mlir};

#[mlir::op(
    "t.addi",
    format = "$lhs `,` $rhs (`overflow` `` $overflowFlags^)? attr-dict `:` type($result)",
    traits(IsCommutative, SameOperandsAndResultType)
)]
pub struct AddI {
    pub lhs: ValueId,
    pub rhs: ValueId,
    #[name = "overflowFlags"]
    #[attr(default = "none")]
    pub overflow_flags: Overflow,
    pub result: Ty,
}

/// `Pure` = `AlwaysSpeculatableImplTrait` + `NoMemoryEffect`（宏里展开成两位）
#[mlir::op(
    "t.neg",
    format = "$x attr-dict `:` type($result)",
    traits(Pure, SameOperandsAndResultType)
)]
pub struct Neg {
    pub x: ValueId,
    pub result: Ty,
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
    pub result: Ty,
}

#[mlir::op(
    "t.arg",
    format = "attr-dict `:` type($result)"
)]
pub struct Arg {
    pub result: Ty,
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

/// 64 位机器码（`mcfmt` 总宽 64）：最高位固定为 1，三个寄存器、8 位功能码、3 位操作码、2 位长度
#[mlir::op(
    "t.wide",
    format = "$rs1 `,` $rs2 attr-dict `:` type($rs1) `,` type($rs2) `->` type($rd)",
    asmfmt = "`t.wide` $rd `,` $rs1 `,` $rs2",
    mcfmt = "100000000000000000000000000000000000 rs2:5 rs1:5 rd:5 00010110 001 00"
)]
#[derive(PartialEq)]
pub struct Wide {
    #[dtype(reg = RvGpr)]
    pub rs1: ValueId,
    #[dtype(reg = RvGpr)]
    pub rs2: ValueId,
    #[dtype]
    pub rd: RvGpr,
}

/// 两组任意个的 operand（有分段属性），连同一个有缺省值的属性、一个字符串
#[mlir::op(
    "t.two",
    format = "$a `;` $b (`mode` $mode^)? $tag attr-dict `:` type($a) `;` type($b)"
)]
#[derive(PartialEq)]
pub struct Two {
    pub a: Vec<ValueId>,
    pub b: Vec<ValueId>,
    #[attr(default = "fast")]
    pub mode: Mode,
    pub tag: String,
}

/// 标志
#[mlir::attr(
    "t.overflow",
    format = "`<` $value `>`",
    bits = ", "
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum Overflow {
    none = 0,
    nsw = 1,
    nuw = 2,
}

/// 不带尖括号的枚举 `#t<mode fast>`
#[mlir::attr(
    "t.mode",
    format = "$value"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum Mode {
    fast,
    slow,
}

#[mlir::dialect(
    "t",
    attrs(
        Mode,
        Overflow
    )
)]
struct T;

fn dialects() -> Dialects {
    let mut t = T::default();
    t.register_op::<AddI>();
    t.register_op::<CmpI>();
    t.register_op::<Neg>();
    t.register_op::<Arg>();
    t.register_op::<Ret>();
    t.register_op::<Madd>();
    t.register_op::<Fsel>();
    let mut d = Dialects::new();
    d.add(t);
    d
}

fn round_trip(custom: &str, generic: &str) {
    let (d, mut ctx) = (dialects(), Context::new());
    d.declare(&mut ctx);
    let mut cfg = d.parse(&ctx, custom, &crate::test_exec()).unwrap_or_else(|e| panic!("parse custom: {e}"));
    let ir = StaticSingleAssignment::new(&mut cfg);
    assert_eq!(d.print(&ctx, &ir, false, &crate::test_exec()), custom);
    assert_eq!(d.print(&ctx, &ir, true, &crate::test_exec()), generic);
    let mut cfg = d.parse(&ctx, generic, &crate::test_exec()).unwrap_or_else(|e| panic!("parse generic: {e}"));
    assert_eq!(d.print(&ctx, &StaticSingleAssignment::new(&mut cfg), false, &crate::test_exec()), custom);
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
    d.declare(&mut ctx);
    let mut cfg = d.parse(&ctx, "%0 = t.arg : i32\n%1 = t.addi %0, %0 : i32\n", &crate::test_exec()).unwrap();
    let ir = StaticSingleAssignment::new(&mut cfg);
    let ops: Vec<_> = ir.block(ir.cfg().top()).ops().collect();
    assert!(!ctx.has_trait(ir.op(ops[0]).data(), Traits::IS_COMMUTATIVE));
    assert!(ctx.has_trait(ir.op(ops[1]).data(), Traits::IS_COMMUTATIVE));
    assert!(ctx.has_trait(ir.op(ops[1]).data(), Traits::SAME_OPERANDS_AND_RESULT_TYPE));
    assert!(!ctx.has_trait(ir.op(ops[1]).data(), Traits::IS_TERMINATOR));
}

/// 正例：`traits(Pure)` 两位都设上，访存声明为空（不碰内存）
#[test]
fn pure_sets_speculatable_and_no_memory_effect() {
    let d = dialects();
    let mut ctx = Context::new();
    d.declare(&mut ctx);
    let mut cfg = d.parse(&ctx, "%0 = t.arg : i32\n%1 = t.neg %0 : i32\n", &crate::test_exec()).unwrap();
    let ir = StaticSingleAssignment::new(&mut cfg);
    let ops: Vec<_> = ir.block(ir.cfg().top()).ops().collect();
    assert!(ctx.has_trait(ir.op(ops[1]).data(), Traits::ALWAYS_SPECULATABLE_IMPL_TRAIT));
    assert!(ctx.has_trait(ir.op(ops[1]).data(), Traits::NO_MEMORY_EFFECT));
    assert!(ctx.has_trait(ir.op(ops[1]).data(), Traits::SAME_OPERANDS_AND_RESULT_TYPE));
    assert_eq!(d.mem_access(&ctx, &ir, ops[1]).map(|a| a.len()), Some(0));
}

/// 反例：没写 `Pure` 的 op 两位都没有，访存不明
#[test]
fn without_pure_neither_bit() {
    let d = dialects();
    let mut ctx = Context::new();
    d.declare(&mut ctx);
    let mut cfg = d.parse(&ctx, "%0 = t.arg : i32\n%1 = t.addi %0, %0 : i32\n", &crate::test_exec()).unwrap();
    let ir = StaticSingleAssignment::new(&mut cfg);
    let ops: Vec<_> = ir.block(ir.cfg().top()).ops().collect();
    assert!(!ctx.has_trait(ir.op(ops[1]).data(), Traits::ALWAYS_SPECULATABLE_IMPL_TRAIT));
    assert!(!ctx.has_trait(ir.op(ops[1]).data(), Traits::NO_MEMORY_EFFECT));
    assert!(d.mem_access(&ctx, &ir, ops[1]).is_none());
}

#[test]
fn conditional_implicit_operand() {
    round_trip(
        "%0 = t.arg : !aarch64.x<0>\n%1 = t.arg : !aarch64.nzcv\n%2 = t.fsel %0 dyn implicit(%1) : !aarch64.x<0>, !aarch64.nzcv -> !aarch64.x<2>\n%3 = t.fsel %0 : !aarch64.x<0> -> !aarch64.x<2>\nt.ret %2, %3 : !aarch64.x<2>, !aarch64.x<2>\n",
        "%0 = \"t.arg\"() : () -> !aarch64.x<0>\n%1 = \"t.arg\"() : () -> !aarch64.nzcv\n%2 = \"t.fsel\"(%0, %1) <{dynamic}> : (!aarch64.x<0>, !aarch64.nzcv) -> !aarch64.x<2>\n%3 = \"t.fsel\"(%0) : (!aarch64.x<0>) -> !aarch64.x<2>\n\"t.ret\"(%2, %3) : (!aarch64.x<2>, !aarch64.x<2>) -> ()\n",
    );
}

/// `Op::SLOTS`：每个字段一项、按字段次序；属性槽 `Option` 与单元属性可缺；`from_op` 按它分组；`OPCODE` 缺省为 `None`
#[test]
fn slots() {
    let s = <crate::dialects::cf::CondBr as Op>::SLOTS;
    let got: Vec<(Option<Part>, &str, SlotArity)> = s.iter().map(|x| (x.part, x.name, x.arity)).collect();
    assert_eq!(
        got,
        [
            (Some(Part::Operands), "condition", SlotArity::One),
            (None, "branch_weights", SlotArity::Optional),
            (Some(Part::Successors), "trueDest", SlotArity::One),
            (Some(Part::Operands), "trueDestOperands", SlotArity::Variadic),
            (Some(Part::Successors), "falseDest", SlotArity::One),
            (Some(Part::Operands), "falseDestOperands", SlotArity::Variadic),
        ]
    );
    assert_eq!(s[1].dense, Some("i32"));
    let f = <crate::dialects::scf::For as Op>::SLOTS;
    let unsigned = f.iter().find(|x| x.name == "unsignedCmp").expect("unsignedCmp");
    assert_eq!((unsigned.part, unsigned.arity, unsigned.rust), (None, SlotArity::Optional, "bool"));
    let results = f.iter().find(|x| x.part == Some(Part::Results)).expect("results");
    assert_eq!((results.name, results.arity), ("results", SlotArity::Variadic));
    assert_eq!(<AddI as Op>::OPCODE, None);
}

/// `mcfmt` 总宽 64：汇编 ⇒ 8 字节小端；8 字节读回 ⇒ 同一条汇编、再编码不变；高位（第 63 位）也在
#[test]
fn mcfmt_64_bit() {
    use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McCursor, McOut, MCParse, MCPrint};
    let ctx = Context::new();
    let asm = "t.wide a0, a1, a2";
    let word: u64 = 1 << 63 | 12 << 23 | 11 << 18 | 10 << 13 | 0x16 << 5 | 1 << 2;
    let bytes = word.to_le_bytes();
    let mut cfg = ControlFlowGraph::new(&ctx);
    let top = cfg.top();
    let mut ssa = StaticSingleAssignment::new(&mut cfg);
    let t = Wide::asm_parse(&ctx, &mut ssa, &mut AsmCursor::new(asm, top)).unwrap_or_else(|e| panic!("读 `{asm}`：{e}"));
    let mut out = McOut::new();
    t.mc_print(&ctx, &ssa, &mut out).unwrap();
    assert_eq!(out.into_parts().0, bytes, "`{asm}` 的编码");
    let mut cfg = ControlFlowGraph::new(&ctx);
    let top = cfg.top();
    let mut ssa = StaticSingleAssignment::new(&mut cfg);
    let mut p = McCursor::new(&bytes, top);
    let t = Wide::mc_parse(&ctx, &mut ssa, &mut p).unwrap_or_else(|e| panic!("读 {word:#018x}：{e}"));
    assert!(p.done(), "8 个字节读完");
    assert_eq!(t.asm_print(&ctx, &ssa, &AsmPrinter::new()).unwrap(), asm);
    let mut out = McOut::new();
    t.mc_print(&ctx, &ssa, &mut out).unwrap();
    assert_eq!(out.into_parts().0, bytes, "读回再编码");
}

#[test]
fn affine_map_round_trips() {
    let ctx = Context::new();
    for text in ["(d0, d1, d2) -> (d0, d2)", "(d0, d1)[s0] -> (d0 + s0, d1 * 4, d1 floordiv 2, d0 mod 3)", "() -> (0)"] {
        let m = AffineMap::parse(text).unwrap();
        assert_eq!(format!("{m}"), text);
        let a = m.attr(&ctx);
        assert_eq!(Printer::attr_text(&ctx, a), format!("affine_map<{text}>"));
        assert_eq!(AffineMap::of(a, &ctx), Some(m));
    }
}

#[test]
fn affine_set_round_trips() {
    let text = "(d0)[s0] : (d0 - s0 >= 0, d0 - 10 == 0)";
    let s = AffineSet::parse(text).unwrap();
    assert_eq!(format!("{s}"), text);
    let ctx = Context::new();
    assert_eq!(AffineSet::of(s.attr(&ctx), &ctx), Some(s));
}

/// 写错的、不是仿射的都读不出
#[test]
fn affine_rejects_bad_text() {
    for bad in ["", "(d0) -> (d1)", "(d0 -> (d0)", "(d0) (d0)", "(d0)[s0] -> (s1)", "(d0) -> (d0 * d0)", "(d0, d0) -> (d0)", "(d0) -> (4 mod d0)", "(d0) -> (d0) x"] {
        assert_eq!(AffineMap::parse(bad), None, "`{bad}`");
    }
    for bad in ["", "(d0) : (d0 > 0)", "(d0) : (d1 >= 0)", "(d0) (d0 >= 0)", "(d0) : (d0 >= 0", "(d0) : (d0 * d0 >= 0)"] {
        assert_eq!(AffineSet::parse(bad), None, "`{bad}`");
    }
}

/// 把 `op` 的 operand 分组并成一组：字段读取与 `from_op` 只能按槽位表和分段属性重新分
fn ungroup_operands(ir: &mut StaticSingleAssignment<'_>, op: OpId) {
    ir.op_mut(op).edit(|o, _| {
        let n = u32::try_from(o.operands().len()).expect("operand 个数");
        o.set_group_sizes(Part::Operands, [n]);
    });
}

/// `<字段>_of`：恰一个、可缺、任意个、开关、原样存的属性，各读到这个字段，与转出整个结构体一致；分组并掉后照样读对
#[test]
fn field_readers_read_the_field() {
    let (d, ctx) = (dialects(), Context::new());
    let src = "%0 = t.arg : !aarch64.x<0>\n%1 = t.arg : !aarch64.nzcv\n%2 = t.fsel %0 dyn implicit(%1) : !aarch64.x<0>, !aarch64.nzcv -> !aarch64.x<2>\n%3 = t.fsel %0 : !aarch64.x<0> -> !aarch64.x<2>\n%4 = t.arg : i32\n%5 = t.addi %4, %4 overflow<nsw> : i32\nt.ret %2, %3 : !aarch64.x<2>, !aarch64.x<2>\n";
    let mut cfg = d.parse(&ctx, src, &crate::test_exec()).unwrap_or_else(|e| panic!("parse: {e}"));
    let mut ir = StaticSingleAssignment::new(&mut cfg);
    let ops: Vec<_> = ir.block(ir.cfg().top()).ops().collect();
    let v: Vec<ValueId> = ops[..6].iter().map(|&o| ir.op(o).results()[0]).collect();
    for grouped in [true, false] {
        assert_eq!((Fsel::rn_of(&ir, ops[2]), Fsel::flags_of(&ir, ops[2]), Fsel::dynamic_of(&ir, ops[2])), (Some(v[0]), Some(Some(v[1])), Some(true)), "grouped: {grouped}");
        assert_eq!((Fsel::rn_of(&ir, ops[3]), Fsel::flags_of(&ir, ops[3]), Fsel::dynamic_of(&ir, ops[3])), (Some(v[0]), Some(None), Some(false)), "grouped: {grouped}");
        let whole: Fsel = ir.op(ops[2]).get().expect("t.fsel");
        assert_eq!((whole.rn, whole.flags, whole.dynamic), (v[0], Some(v[1]), true), "grouped: {grouped}");
        ungroup_operands(&mut ir, ops[2]);
        ungroup_operands(&mut ir, ops[3]);
    }
    assert_eq!((AddI::lhs_of(&ir, ops[5]), AddI::rhs_of(&ir, ops[5])), (Some(v[4]), Some(v[4])));
    assert_eq!(ir.op(ops[5]).get::<AddI>().map(|a| a.overflow_flags), Some(Overflow::nsw));
    assert_eq!(Ret::operands_of(&ir, ops[6]), Some(&v[2..4]));
}

/// 反例：op 不是这一种时什么都读不到，哪怕个数正好
#[test]
fn field_readers_refuse_another_op() {
    let (d, ctx) = (dialects(), Context::new());
    let mut cfg = d.parse(&ctx, "%0 = t.arg : i32\n%1 = t.cmpi slt, %0, %0 : i32\nt.ret %0 : i32\n", &crate::test_exec()).unwrap_or_else(|e| panic!("parse: {e}"));
    let ir = StaticSingleAssignment::new(&mut cfg);
    let ops: Vec<_> = ir.block(ir.cfg().top()).ops().collect();
    assert_eq!((AddI::lhs_of(&ir, ops[1]), AddI::rhs_of(&ir, ops[1])), (None, None));
    assert_eq!((Fsel::flags_of(&ir, ops[1]), Fsel::dynamic_of(&ir, ops[1])), (None, None));
    assert_eq!(Ret::operands_of(&ir, ops[1]), None);
    assert_eq!(Neg::x_of(&ir, ops[2]), None);
}

/// `to_op`：properties 按槽位次序、分段属性在最后，可丢弃属性照带；`from_op` 读回同一个结构体，分组并掉后按分段属性重新分
#[test]
fn op_to_operation_and_back() {
    let mut ctx = Context::new();
    dialects().declare(&mut ctx);
    let mut cfg = ControlFlowGraph::new(&ctx);
    let mut ssa = StaticSingleAssignment::new(&mut cfg);
    let v: Vec<ValueId> = (0..3).map(|_| ssa.forward(Ty::I32)).collect();
    let two = Two { a: vec![v[0]], b: vec![v[1], v[2]], mode: Mode::fast, tag: "x\"y".into(), attrs: vec![(ctx.sym("foo"), Attr::UNIT)] };
    let mut op = two.to_op(&ctx);
    let sizes = ctx.attr(AttrData::DenseArray { elem: Ty::I32, values: Box::new([1, 2]) });
    assert_eq!(op.named::<Two>(&ctx).map(|(n, _)| n).collect::<Vec<_>>(), ["mode", "tag", "operandSegmentSizes", "foo"]);
    assert_eq!(op.prop_at(2), Some(sizes));
    // 缺省值写成属性，读回时就是它
    let mode = op.prop_at(0);
    assert_eq!(mode.map(|a| Printer::attr_text(&ctx, a)).as_deref(), Some("#t<mode fast>"));
    let whole = two;
    assert_eq!(Two::from_op(&op, &ctx), Some(whole.clone()));
    ctx.declare_slots(100, Two::SLOTS, Two::SEGMENTS);
    op.set_kind(Some(100));
    op.set_group_sizes(Part::Operands, [3]);
    assert_eq!(Two::from_op(&op, &ctx), Some(whole));
    // 反例：分段之和对不上、属性的种类不对、别的 op
    let mut bad = op.clone();
    bad.props_mut()[2] = Some(ctx.attr(AttrData::DenseArray { elem: Ty::I32, values: Box::new([1, 1]) }));
    assert_eq!(Two::from_op(&bad, &ctx), None);
    op.props_mut()[1] = Some(Attr::UNIT);
    assert_eq!(Two::from_op(&op, &ctx), None);
    assert!(Neg::from_op(&op, &ctx).is_none());
}

/// 与缺省值相等的不算出现
#[test]
fn default_values_are_not_present() {
    let mut ctx = Context::new();
    dialects().declare(&mut ctx);
    let ctx = &ctx;
    let (flags, mode) = (&AddI::SLOTS[2], &Two::SLOTS[2]);
    assert_eq!((Overflow::absent(ctx, flags), Mode::absent(ctx, mode)), (Overflow::none, Mode::fast));
    assert!(!Overflow::none.present(ctx, flags) && !Mode::fast.present(ctx, mode));
    assert!(Overflow::nsw.present(ctx, flags) && Mode::slow.present(ctx, mode));
    // 写了的按写的读；名字不同、带类型、不是枚举的都读不出
    let attr = |text| crate::Cursor::parse_attr(ctx, text).unwrap_or_else(|e| panic!("{text}: {e}"));
    assert_eq!(<Overflow as PropValue>::from_attr(ctx, Some(attr("#t.overflow<nsw, nuw>")), flags), Ok(Overflow::nsw | Overflow::nuw));
    for text in ["#u.overflow<none>", "#t.overflow<none> : i32", "#t<mode fast>", "1 : i32"] {
        assert_eq!(<Overflow as PropValue>::from_attr(ctx, Some(attr(text)), flags), Err(()), "{text}");
    }
    assert!(crate::Cursor::parse_attr(ctx, "#t<mode quick>").is_err());
}
