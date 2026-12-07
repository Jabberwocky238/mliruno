//! [`SymbolTable`]：符号表 op（一个 region、一个块，如 `builtin.module`）里按 `sym_name` 查 op

use mlircontext::{Attribute, OpId};

use super::SsaCfg;
use super::op_ref::OpRef;

/// 符号表 op 的查询：[`TryFrom`] 一个 op 句柄（只有一个 region、一个块时成立），再 [`lookup`](Self::lookup)
#[derive(Debug, Clone, Copy)]
pub struct SymbolTable<'s, 'a> {
    op: OpRef<&'s SsaCfg<'a>>,
}

impl<'s, 'a> TryFrom<OpRef<&'s SsaCfg<'a>>> for SymbolTable<'s, 'a> {
    type Error = OpRef<&'s SsaCfg<'a>>;

    /// 不是"一个 region、一个块"的 op 原样退回
    #[inline]
    fn try_from(op: OpRef<&'s SsaCfg<'a>>) -> Result<Self, Self::Error> {
        match op.regions() {
            &[r] if op.read_ssa().region_ref(r).blocks().len() == 1 => Ok(Self { op }),
            _ => Err(op),
        }
    }
}

impl<'s, 'a> SymbolTable<'s, 'a> {
    /// 符号表 op 本身
    #[inline]
    pub fn op(&self) -> OpRef<&'s SsaCfg<'a>> {
        self.op
    }

    /// 块里 `sym_name`（属性或特性）为 `name` 的 op
    pub fn lookup(&self, name: &str) -> Option<OpId> {
        let ssa = self.op.read_ssa();
        let block = ssa.region_ref(self.op.region(0)).blocks()[0];
        let unit = Attribute::Unit;
        ssa.block(block).ops().find(|&o| matches!(ssa.op_ref(o).data().prop_or_attr_ref("sym_name", &unit), Some(Attribute::Str { lit, .. }) if **lit == *name))
    }
}

#[cfg(test)]
mod tests {
    use mlircontext::Context;

    use crate::dialects::{arith, builtin, func};
    use super::SymbolTable;
    use crate::{Dialect, Dialects, SsaCfg};

    fn dialects() -> Dialects {
        let mut b = builtin::BuiltinDialect::default();
        b.register_op::<builtin::ModuleOp>();
        let mut f = func::FuncDialect::default();
        f.register_op::<func::FuncOp>();
        f.register_op::<func::Return>();
        let mut a = arith::ArithDialect::default();
        a.register_op::<arith::AddI>();
        let mut d = Dialects::new();
        d.add(b);
        d.add(f);
        d.add(a);
        d
    }

    const SRC: &str = "module {
  func.func @f(%arg0: i32) -> i32 {
    %0 = arith.addi %arg0, %arg0 : i32
    return %0 : i32
  }
  func.func @g() {
    return
  }
}
";

    fn parse<'a>(ctx: &'a Context, ds: &Dialects) -> SsaCfg<'a> {
        ds.parse(ctx, SRC, &moremath::ThreadSingle).unwrap()
    }

    #[test]
    fn lookup_by_sym_name() {
        let (ctx, ds) = (Context::new(), dialects());
        let ssa = parse(&ctx, &ds);
        let m = ssa.block(ssa.top()).first_op().unwrap();
        let t = SymbolTable::try_from(ssa.op_ref(m)).unwrap();
        let g = t.lookup("g").unwrap();
        assert_eq!(ssa.op_ref(g).get::<func::FuncOp>().unwrap().sym_name, "g");
        assert!(t.lookup("h").is_none());
        // 函数体有两个块以上才不是符号表；单块的 func 也算（同 MLIR 只看形状）
        let add = ssa.all_ops().find(|&o| ssa.op_ref(o).is::<arith::AddI>()).unwrap();
        assert!(SymbolTable::try_from(ssa.op_ref(add)).is_err());
    }
}
