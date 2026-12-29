//! 冒烟测试：建 op、按类型取回、方言前缀索引、custom 形式经结构体读写。

use mlircontext::{At, Context, ControlFlowGraph, Interners, Op, Operation, StaticSingleAssignment, Ty, ValueId};
use mlirformat::{Cursor, Dialect, Dialects, IRParse, IRPrint, OpTable, ParseError, Printer};

/// `test.add %a, %b : t`
#[derive(Debug, Default)]
struct AddOp {
    lhs: ValueId,
    rhs: ValueId,
    ty: Ty,
}

impl Op for AddOp {
    const NAME: &str = "add";
    const DIALECT: &str = "test";

    fn to_op(&self, itn: &Interners) -> Operation {
        Operation::new(itn.sym("test.add")).with_operand(self.lhs).with_operand(self.rhs).with_result(self.ty)
    }

    fn from_op(op: &Operation, itn: &Interners) -> Option<Self> {
        match (itn.sym_str(op.name()), op.operands(), op.result_types()) {
            ("test.add", [lhs, rhs], [ty]) => Some(AddOp { lhs: *lhs, rhs: *rhs, ty: *ty }),
            _ => None,
        }
    }
}

impl<'a> IRParse<'a> for AddOp {
    fn ir_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let lhs = p.value(ssa)?;
        p.expect(",")?;
        let rhs = p.value(ssa)?;
        p.expect(":")?;
        let ty = p.ty()?;
        p.typed(ssa, lhs, ty);
        p.typed(ssa, rhs, ty);
        Ok(AddOp { lhs, rhs, ty })
    }
}

impl mlirformat::IRVerify for AddOp {}
impl mlirformat::MemAccess for AddOp {}

impl IRPrint for AddOp {
    fn ir_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, p: &Printer<'_>) -> String {
        format!(" {}, {} : {}", p.value(self.lhs), p.value(self.rhs), Printer::type_text(ssa.cfg().interners(), self.ty))
    }
}

/// `test.arg : t`：给测试一个值的来源
#[derive(Debug, Default)]
struct ArgOp {
    ty: Ty,
}

impl Op for ArgOp {
    const NAME: &str = "arg";
    const DIALECT: &str = "test";

    fn to_op(&self, itn: &Interners) -> Operation {
        Operation::new(itn.sym("test.arg")).with_result(self.ty)
    }

    fn from_op(op: &Operation, itn: &Interners) -> Option<Self> {
        match (itn.sym_str(op.name()), op.operands(), op.result_types()) {
            ("test.arg", [], [ty]) => Some(ArgOp { ty: *ty }),
            _ => None,
        }
    }
}

impl<'a> IRParse<'a> for ArgOp {
    fn ir_parse(_ctx: &Context, _ssa: &mut StaticSingleAssignment<'_>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        p.expect(":")?;
        Ok(ArgOp { ty: p.ty()? })
    }
}

impl mlirformat::IRVerify for ArgOp {}
impl mlirformat::MemAccess for ArgOp {}

impl IRPrint for ArgOp {
    fn ir_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, _p: &Printer<'_>) -> String {
        format!(" : {}", Printer::type_text(ssa.cfg().interners(), self.ty))
    }
}

#[derive(Default)]
struct TestDialect {
    ops: OpTable,
}

impl Dialect for TestDialect {
    const NAMESPACE: &str = "test";

    fn ops(&self) -> &OpTable {
        &self.ops
    }

    fn ops_mut(&mut self) -> &mut OpTable {
        &mut self.ops
    }
}

fn dialects() -> Dialects {
    let mut d = TestDialect::default();
    d.register_op::<AddOp>();
    d.register_op::<ArgOp>();
    let mut all = Dialects::new();
    all.add(d);
    all
}

#[test]
fn create_and_get() {
    let mut cfg = ControlFlowGraph::new(&Context::new());
    let mut ir = StaticSingleAssignment::new(&mut cfg);
    let itn = ir.cfg().interners().clone();
    let top = ir.cfg().top();
    let c = ir.create(ArgOp { ty: Ty::I32 }.to_op(&itn));
    ir.op_mut(c).insert(At::End(top));
    let v = ir.op(c).results()[0];
    let add = ir.create(AddOp { lhs: v, rhs: v, ty: Ty::I32 }.to_op(&itn));
    ir.op_mut(add).insert(At::End(top));

    assert!(ir.op(add).is::<AddOp>());
    assert!(!ir.op(c).is::<AddOp>());
    let a = ir.op(add).get::<AddOp>().unwrap();
    assert_eq!((a.lhs, a.rhs, a.ty), (v, v, Ty::I32));
    assert_eq!(ir.value(v).uses().len(), 2);
    assert_eq!(ir.op(add).data().operand_group(1), &[v]);
}

#[test]
fn dialect_prefix_lookup() {
    let all = dialects();
    let add = all.lookup("test.add").unwrap();
    assert_eq!((add.dialect, add.name), ("test", "add"));
    assert!(all.lookup("test.add.x").is_none());
    assert!(all.lookup("test.sub").is_none());
    assert!(all.lookup("arith.add").is_none());
    assert!(all.lookup("testadd").is_none());
}

#[test]
fn custom_round_trip() {
    let (all, ctx) = (dialects(), Context::new());
    let src = "%0 = test.arg : i32\n%1 = test.add %0, %0 : i32\n";
    let mut cfg = all.parse(&ctx, src, &test_exec()).unwrap();
    let ir = StaticSingleAssignment::new(&mut cfg);
    assert_eq!(all.print(&ctx, &ir, false, &test_exec()), src);
    let generic = all.print(&ctx, &ir, true, &test_exec());
    assert_eq!(generic, "%0 = \"test.arg\"() : () -> i32\n%1 = \"test.add\"(%0, %0) : (i32, i32) -> i32\n");
    let mut cfg = all.parse(&ctx, &generic, &test_exec()).unwrap();
    let again = StaticSingleAssignment::new(&mut cfg);
    assert_eq!(all.print(&ctx, &again, false, &test_exec()), src);
}

#[test]
fn unregistered_is_an_error() {
    let (all, ctx) = (dialects(), Context::new());
    assert!(all.parse(&ctx, "%0 = test.nope : i32\n", &test_exec()).is_err());
    assert!(all.parse(&ctx, "%0 = \"test.nope\"() : () -> i32\n", &test_exec()).is_err());
    // 名字对但形状不对：转不成结构体
    assert!(all.parse(&ctx, "%0 = \"test.add\"() : () -> i32\n", &test_exec()).is_err());
}

/// 测试统一用多线程执行器，线程数取全局默认（工作区 .cargo/config.toml 的 FUNCTABLE_THREADS）
fn test_exec() -> functable::MultiThreadExecutor {
    functable::MultiThreadExecutor::default()
}

/// 成批删与逐个删，留下的使用一样、次序也一样
#[test]
fn erase_ops_keeps_the_order_of_uses() {
    let left = |batch: bool| {
        let mut cfg = ControlFlowGraph::new(&Context::new());
        let mut ssa = StaticSingleAssignment::new(&mut cfg);
        let top = ssa.cfg().top();
        let src = ssa.create(Operation::default().with_result(Ty::I32));
        ssa.op_mut(src).insert(At::End(top));
        let v = ssa.op(src).results()[0];
        let users: Vec<_> = (0..60)
            .map(|_| {
                let o = ssa.create(Operation::default().with_operand(v).with_result(Ty::I32));
                ssa.op_mut(o).insert(At::End(top));
                o
            })
            .collect();
        let gone: Vec<_> = users.iter().copied().enumerate().filter(|(i, _)| i % 3 != 1).map(|(_, o)| o).collect();
        if batch {
            ssa.erase_ops(&gone);
        } else {
            gone.iter().for_each(|&o| ssa.op_mut(o).erase());
        }
        ssa.value(v).uses().iter().map(|u| users.iter().position(|&o| o == u.op)).collect::<Vec<_>>()
    };
    let users = left(true);
    assert_eq!(users.len(), 20);
    assert_eq!(users, left(false));
}
