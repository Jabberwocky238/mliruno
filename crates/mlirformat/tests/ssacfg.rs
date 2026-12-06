//! SsaCfg 冒烟测试：建 op、按类型取回、方言前缀索引、custom 形式经结构体读写。

use mlircontext::{Context, IntoStatic, Op, Operation, OperationState, Type, ValueId};
use mlirformat::{At, Cursor, Dialect, Dialects, IRParse, IRPrint, OpTable, ParseError, Printer, SsaCfg};

/// `test.add %a, %b : t`
#[derive(Debug, Default)]
struct AddOp {
    lhs: ValueId,
    rhs: ValueId,
    ty: Type<'static>,
}

impl TryFrom<&Operation<'_>> for AddOp {
    type Error = ();

    fn try_from(op: &Operation<'_>) -> Result<Self, ()> {
        match (&**op.name(), op.operands(), op.result_types()) {
            ("test.add", [lhs, rhs], [ty]) => Ok(AddOp { lhs: *lhs, rhs: *rhs, ty: ty.clone().into_static() }),
            _ => Err(()),
        }
    }
}

impl<'a> Op<'a> for AddOp {
    const NAME: &str = "add";
    const DIALECT: &str = "test";

    fn state(&self) -> OperationState<'a> {
        OperationState::default().operand(self.lhs).operand(self.rhs).result(self.ty.clone())
    }
}

impl<'a> IRParse<'a> for AddOp {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let lhs = p.value(ssa)?;
        p.expect(",")?;
        let rhs = p.value(ssa)?;
        p.expect(":")?;
        let ty = p.ty()?;
        p.typed(ssa, lhs, ty.clone());
        p.typed(ssa, rhs, ty.clone());
        Ok(AddOp { lhs, rhs, ty: ty.into_static() })
    }
}

impl IRPrint for AddOp {
    fn ir_print(&self, _ctx: &Context, _ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        format!(" {}, {} : {}", p.value(self.lhs), p.value(self.rhs), self.ty)
    }
}

/// `test.arg : t`：给测试一个值的来源
#[derive(Debug, Default)]
struct ArgOp {
    ty: Type<'static>,
}

impl TryFrom<&Operation<'_>> for ArgOp {
    type Error = ();

    fn try_from(op: &Operation<'_>) -> Result<Self, ()> {
        match (&**op.name(), op.operands(), op.result_types()) {
            ("test.arg", [], [ty]) => Ok(ArgOp { ty: ty.clone().into_static() }),
            _ => Err(()),
        }
    }
}

impl<'a> Op<'a> for ArgOp {
    const NAME: &str = "arg";
    const DIALECT: &str = "test";

    fn state(&self) -> OperationState<'a> {
        OperationState::default().result(self.ty.clone())
    }
}

impl<'a> IRParse<'a> for ArgOp {
    fn ir_parse(_ctx: &Context, _ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        p.expect(":")?;
        Ok(ArgOp { ty: p.ty()?.into_static() })
    }
}

impl IRPrint for ArgOp {
    fn ir_print(&self, _ctx: &Context, _ssa: &SsaCfg<'_>, _p: &Printer<'_>) -> String {
        format!(" : {}", self.ty)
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
    let mut ir = SsaCfg::new();
    let top = ir.top();
    let c = ir.create("test.arg", OperationState::default().result(Type::int(32)));
    ir.insert(c, At::End(top));
    let v = ir.result(c, 0);
    let add = ir.create("test.add", OperationState::default().operand(v).operand(v).result(Type::int(32)));
    ir.insert(add, At::End(top));

    assert!(ir.is::<AddOp>(add));
    assert!(!ir.is::<AddOp>(c));
    let a = ir.get::<AddOp>(add).unwrap();
    assert_eq!((a.lhs, a.rhs, &a.ty), (v, v, &Type::int(32)));
    assert_eq!(ir.uses(v).len(), 2);
    assert_eq!(ir.op(add).operand_group(1), &[v]);
}

#[test]
fn dialect_prefix_lookup() {
    let all = dialects();
    let add = all.lookup("test.add").unwrap();
    assert_eq!((add.dialect(), add.name()), ("test", "add"));
    assert!(all.lookup("test.sub").is_none());
    assert!(all.lookup("arith.add").is_none());
    assert!(all.lookup("testadd").is_none());
}

#[test]
fn custom_round_trip() {
    let (all, ctx) = (dialects(), Context::new());
    let src = "%0 = test.arg : i32\n%1 = test.add %0, %0 : i32\n";
    let ir = mlirformat::parse(&all, &ctx, src, &moremath::ThreadSingle).unwrap();
    assert_eq!(mlirformat::print(&all, &ctx, &ir, false, &moremath::ThreadSingle), src);
    let generic = mlirformat::print(&all, &ctx, &ir, true, &moremath::ThreadSingle);
    assert_eq!(generic, "%0 = \"test.arg\"() : () -> i32\n%1 = \"test.add\"(%0, %0) : (i32, i32) -> i32\n");
    let again = mlirformat::parse(&all, &ctx, &generic, &moremath::ThreadSingle).unwrap();
    assert_eq!(mlirformat::print(&all, &ctx, &again, false, &moremath::ThreadSingle), src);
}

#[test]
fn unregistered_is_an_error() {
    let (all, ctx) = (dialects(), Context::new());
    assert!(mlirformat::parse(&all, &ctx, "%0 = test.nope : i32\n", &moremath::ThreadSingle).is_err());
    assert!(mlirformat::parse(&all, &ctx, "%0 = \"test.nope\"() : () -> i32\n", &moremath::ThreadSingle).is_err());
    // 名字对但形状不对：转不成结构体
    assert!(mlirformat::parse(&all, &ctx, "%0 = \"test.add\"() : () -> i32\n", &moremath::ThreadSingle).is_err());
}
