//! SsaCfg 冒烟测试：建 op、按类型取回、方言前缀索引、custom 形式经结构体读写。

use mlircontext::{Context, Interners, IntoStatic, Op, Operation, OperationState, Type, ValueId};
use mlirformat::{At, Cursor, Dialect, Dialects, IRParse, IRPrint, OpTable, ParseError, Printer, SsaCfg};

/// `test.add %a, %b : t`
#[derive(Debug, Default)]
struct AddOp {
    lhs: ValueId,
    rhs: ValueId,
    ty: Type<'static>,
}

impl<'a> Op<'a> for AddOp {
    const NAME: &str = "add";
    const DIALECT: &str = "test";

    fn state(&self, itn: &mlircontext::Interners) -> OperationState<'a> {
        OperationState::default().operand(self.lhs).operand(self.rhs).result_ty(itn.legacy_ty(&self.ty))
    }

    fn from_op(op: &Operation<'a>, itn: &Interners) -> Result<Self, ()> {
        match (&**op.name(), op.operands(), op.result_types()) {
            ("test.add", [lhs, rhs], [ty]) => Ok(AddOp { lhs: *lhs, rhs: *rhs, ty: itn.legacy_type(*ty).clone() }),
            _ => Err(()),
        }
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

impl mlirformat::IRVerify for AddOp {}
impl mlirformat::MemAccess for AddOp {}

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

impl<'a> Op<'a> for ArgOp {
    const NAME: &str = "arg";
    const DIALECT: &str = "test";

    fn state(&self, itn: &mlircontext::Interners) -> OperationState<'a> {
        OperationState::default().result_ty(itn.legacy_ty(&self.ty))
    }

    fn from_op(op: &Operation<'a>, itn: &Interners) -> Result<Self, ()> {
        match (&**op.name(), op.operands(), op.result_types()) {
            ("test.arg", [], [ty]) => Ok(ArgOp { ty: itn.legacy_type(*ty).clone() }),
            _ => Err(()),
        }
    }
}

impl<'a> IRParse<'a> for ArgOp {
    fn ir_parse(_ctx: &Context, _ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        p.expect(":")?;
        Ok(ArgOp { ty: p.ty()?.into_static() })
    }
}

impl mlirformat::IRVerify for ArgOp {}
impl mlirformat::MemAccess for ArgOp {}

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
    let mut ir = SsaCfg::new(&mlircontext::Context::new());
    let top = ir.top();
    let c = ir.create("test.arg", OperationState::default().result_ty(mlircontext::Ty::I32));
    ir.op_mut(c).insert(At::End(top));
    let v = ir.op(c).result(0);
    let add = ir.create("test.add", OperationState::default().operand(v).operand(v).result_ty(mlircontext::Ty::I32));
    ir.op_mut(add).insert(At::End(top));

    assert!(ir.op(add).is::<AddOp>());
    assert!(!ir.op(c).is::<AddOp>());
    let a = ir.op(add).get::<AddOp>().unwrap();
    assert_eq!((a.lhs, a.rhs, &a.ty), (v, v, &Type::int(32)));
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
    let ir = all.parse(&ctx, src, &test_exec()).unwrap();
    assert_eq!(all.print(&ctx, &ir, false, &test_exec()), src);
    let generic = all.print(&ctx, &ir, true, &test_exec());
    assert_eq!(generic, "%0 = \"test.arg\"() : () -> i32\n%1 = \"test.add\"(%0, %0) : (i32, i32) -> i32\n");
    let again = all.parse(&ctx, &generic, &test_exec()).unwrap();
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
