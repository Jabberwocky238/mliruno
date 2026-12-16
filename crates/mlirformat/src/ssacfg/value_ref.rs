//! [`ValueRef`]：值：类型、定义处、使用；`ssa.value(v)` / `ssa.value_mut(v)`

use mlircontext::{BlockId, Ids, Op, OpId, Str, Ty, Type, ValueId};

use super::def::Def;
use super::value_use::Use;
use super::SsaCfg;

/// value 的句柄：`S` 是对 [`SsaCfg`] 的借用，`&SsaCfg` 只能查询，`&mut SsaCfg` 还能修改；读写冲突由借用检查保证
#[derive(Debug, Clone, Copy)]
pub struct ValueRef<S> {
    ssa: S,
    id: ValueId,
}

impl<S> ValueRef<S> {
    #[inline]
    pub(super) fn new(ssa: S, id: ValueId) -> Self {
        Self { ssa, id }
    }

    #[inline]
    pub fn id(&self) -> ValueId {
        self.id
    }
}

impl<'s, 'a> ValueRef<&'s SsaCfg<'a>> {
    #[inline]
    pub fn exists(self) -> bool {
        self.ssa.values.get(self.id).is_some()
    }

    /// 类型的驻留句柄：比较类型、建 op / 改类型时传它（句柄相等 ⇔ 结构相等）；要看结构用 [`Self::ty`]
    #[inline]
    pub fn ty_id(self) -> Ty {
        self.ssa.value_data(self.id).ty
    }

    /// 类型的结构（只借用）。比较类型用 [`Self::ty_id`]，不要复制它
    #[inline]
    pub fn ty(self) -> &'s Type<'a> {
        let v = self.id;
        self.ssa.interners.legacy_type(self.ssa.value_data(v).ty)
    }

    #[inline]
    pub fn loc(self) -> Option<&'s Str<'a>> {
        let v = self.id;
        self.ssa.value_data(v).loc.as_ref()
    }

    #[inline]
    pub fn def(self) -> Def {
        let v = self.id;
        self.ssa.value_data(v).def
    }

    /// The op whose result `v` is
    #[inline]
    pub fn defining_op(self) -> Option<OpId> {
        let v = self.id;
        match self.ssa.value(v).def() {
            Def::Result(o, _) => Some(o),
            Def::Arg(..) | Def::Forward => None,
        }
    }

    /// The uses of `v`, in the order they were made
    #[inline]
    pub fn uses(self) -> &'s [Use] {
        let v = self.id;
        &self.ssa.value_data(v).uses
    }

    #[inline]
    pub fn has_uses(self) -> bool {
        let v = self.id;
        !self.ssa.value(v).uses().is_empty()
    }

    /// 由 op `T` 定义时取出它
    #[inline]
    pub fn defining<T: Op<'a>>(self) -> Option<T> {
        self.ssa.op(self.defining_op()?).get::<T>()
    }

    /// 所在的块：结果所在 op 的块，或者参数所属的块；占位值没有
    #[inline]
    pub fn block(self) -> Option<BlockId> {
        match self.def() {
            Def::Result(op, _) => self.ssa.op(op).parent_block(),
            Def::Arg(b, _) => Some(b),
            Def::Forward => None,
        }
    }
}

impl<'s, 'a> ValueRef<&'s mut SsaCfg<'a>> {
    /// 只读句柄（借用这个可变句柄）
    #[inline]
    pub fn read(&self) -> ValueRef<&SsaCfg<'a>> {
        ValueRef::new(&*self.ssa, self.id)
    }

    #[inline]
    pub fn set_ty(&mut self, ty: Type<'a>) {
        let id = self.ssa.intern_ty(&ty);
        self.set_handle(id);
    }

    /// 改类型为驻留句柄 `id`（op 的结果同步改）
    #[inline]
    pub(super) fn set_handle(&mut self, id: Ty) {
        let v = self.id;
        if let Def::Result(op, i) = self.ssa.value(v).def()
            && let Some(n) = self.ssa.ops.get_mut(op)
            && let Some(t) = n.op.result_types_mut().get_mut(i as usize)
        {
            *t = id;
        }
        self.ssa.value_data_mut(v).ty = id;
    }

    #[inline]
    pub fn set_loc(&mut self, loc: Option<Str<'a>>) {
        let v = self.id;
        self.ssa.value_data_mut(v).loc = loc;
    }

    /// Puts `value` in the place of placeholder `forward` ([`forward`](Self::forward)): each of its
    /// uses becomes a use of `value`, and the placeholder goes
    ///
    /// # Panics
    ///
    /// If `forward` is not a placeholder
    #[inline]
    pub fn define(&mut self, value: ValueId) {
        let forward = self.id;
        assert_eq!(self.ssa.value(forward).def(), Def::Forward, "defining a value that is not a placeholder");
        self.ssa.value_mut(forward).replace_all_uses(value);
        self.ssa.values.take(forward);
    }

    /// Makes every use of `old` a use of `new`
    #[inline]
    pub fn replace_all_uses(&mut self, new: ValueId) {
        let old = self.id;
        self.ssa.value_mut(old).replace_uses_if(new, |_| true);
    }

    /// Makes the uses of `old` that `keep` picks uses of `new`
    pub fn replace_uses_if(&mut self, new: ValueId, mut pick: impl FnMut(Use) -> bool) {
        let old = self.id;
        if old == new {
            return;
        }
        let uses = core::mem::take(&mut self.ssa.value_data_mut(old).uses);
        let mut stay = Ids::new();
        for u in uses {
            if pick(u) {
                self.ssa.node_mut(u.op).op.operands_mut()[u.index as usize] = new;
                self.ssa.value_data_mut(new).uses.push(u);
            } else {
                stay.push(u);
            }
        }
        self.ssa.value_data_mut(old).uses = stay;
    }
}

#[cfg(test)]
mod tests {
    use mlircontext::Context;

    use crate::dialects::{arith, builtin, func};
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
        ds.parse(ctx, SRC, &crate::test_exec()).unwrap()
    }

    #[test]
    fn defining_and_block() {
        let (ctx, ds) = (Context::new(), dialects());
        let mut ssa = parse(&ctx, &ds);
        let add = ssa.all_ops().find(|&o| ssa.op(o).is::<arith::AddI>()).unwrap();
        let (r, a) = (ssa.op(add).result(0), ssa.op(add).operand(0));
        assert!(ssa.value(r).defining::<arith::AddI>().is_some());
        assert!(ssa.value(a).defining::<arith::AddI>().is_none());
        let b = ssa.op(add).parent_block();
        assert_eq!((ssa.value(r).block(), ssa.value(a).block()), (b, b));
        assert_eq!(ssa.value(a).uses().len(), 2);
        ssa.value_mut(r).replace_all_uses(a);
        assert!(!ssa.value(r).has_uses());
    }
}
