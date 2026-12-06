//! SSACFG 冒烟测试：建 op、按类型取回、方言前缀索引。

use mlircontext::{Dialect, Op, OpTable, Operation, Type};
use mlirformat::{At, OperationState, SSACFG};

#[derive(Debug, Default)]
struct AddOp {
    lhs: mlircontext::ValueId,
    rhs: mlircontext::ValueId,
}

impl TryFrom<&Operation<'_>> for AddOp {
    type Error = ();

    fn try_from(op: &Operation<'_>) -> Result<Self, ()> {
        if &**op.name() != "test.add" || op.operands().len() != 2 {
            return Err(());
        }
        Ok(AddOp { lhs: op.operands()[0], rhs: op.operands()[1] })
    }
}

impl Op<'_> for AddOp {
    const NAME: &str = "add";
    const DIALECT: &str = "test";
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

#[test]
fn create_and_get() {
    let mut ir = SSACFG::new();
    let top = ir.top();
    let c = ir.create("test.const", OperationState::default().result(Type::int(32)));
    ir.insert(c, At::End(top));
    let v = ir.result(c, 0);
    let add = ir.create("test.add", OperationState::default().operand(v).operand(v).result(Type::int(32)));
    ir.insert(add, At::End(top));

    assert!(ir.is::<AddOp>(add));
    assert!(!ir.is::<AddOp>(c));
    let a = ir.get::<AddOp>(add).unwrap();
    assert_eq!((a.lhs, a.rhs), (v, v));
    assert_eq!(ir.uses(v).len(), 2);
    assert_eq!(ir.op(add).operand_group(1), &[v]);
}

#[test]
fn dialect_prefix_lookup() {
    let mut d = TestDialect::default();
    assert_eq!(d.register_op::<AddOp>(), 0);
    assert_eq!(d.register_op::<AddOp>(), 0);
    assert_eq!(d.lookup("test.add"), Some(0));
    assert_eq!(d.lookup("test.sub"), None);
    assert_eq!(d.lookup("arith.add"), None);
    assert_eq!(d.lookup("testadd"), None);
}
