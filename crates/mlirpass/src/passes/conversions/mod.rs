//! 方言转换：把一个方言的 op 换成另一个方言的 op（对应 MLIR `mlir/lib/Conversion`），一个转换一个文件。
//!
//! 做法：
//! - 每条转换是一条 [`Rule`]（根是源 op），登记在转换 pass 自己保存的 [`RuleTable`] 里；外部扩展可以往里加。
//! - 转换规则结构体自己带着类型转换器 [`LlvmTypes`]（`index` 的位宽等选项），不靠全局状态。
//! - 驱动 [`Lowering::run`]：先序收集锚点 op 内部的 op，逐个试一次规则；新建的 op 是目标方言，不再看。
//! - 值的类型换了（`index` → `i32`）而使用者还没转换时，两边用 `builtin.unrealized_conversion_cast` 接上
//!   （[`Cast::operand`] / [`Cast::replace`]）；全部转完后由 [`ReconcileUnrealizedCasts`] 消掉成对的转换。
//! - 跑完还剩源方言的 op 就报错（转换不完整）。

mod affine_to_scf;
mod arith_to_llvm;
mod cf_to_llvm;
mod index_to_llvm;
mod reconcile;
mod scf_to_cf;
mod ub_to_llvm;

use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Attribute, BlockId, Extended, IntoStatic, Op, OpId, ShapedKind, Str, Traits, Type, ValueId};
use mlirformat::dialects::builtin::UnrealizedConversionCast;
use mlirformat::{At, Dialects, Exec, SsaCfg, Task};

use crate::{Behaviors, PassCx, PassError, Rewriter, RuleTable};

pub use affine_to_scf::AffineToScf;
pub use arith_to_llvm::ArithToLlvm;
pub use cf_to_llvm::CfToLlvm;
pub use index_to_llvm::IndexToLlvm;
pub use reconcile::ReconcileUnrealizedCasts;
pub use scf_to_cf::ScfToCf;
pub use ub_to_llvm::UbToLlvm;

/// 转到 llvm 方言时的类型转换：`index` → `i<index>`，有符号 / 无符号整数 → 无符号性的整数，向量按元素转
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LlvmTypes {
    index: u32,
}

impl Default for LlvmTypes {
    fn default() -> Self {
        Self { index: 64 }
    }
}

impl LlvmTypes {
    /// `index` 转成 `bits` 位整数
    pub fn new(bits: u32) -> Self {
        Self { index: bits }
    }

    /// `index` 的位宽
    pub fn index_bits(&self) -> u32 {
        self.index
    }

    /// `index` 转成的整数类型
    pub fn index(&self) -> Type<'static> {
        Type::int(self.index)
    }

    /// 转换后的类型；不需要转的原样返回
    pub fn convert(&self, ty: &Type<'_>) -> Type<'static> {
        match ty {
            Type::Index => self.index(),
            Type::Integer { width, .. } => Type::int(*width),
            Type::Shaped(s) if s.kind == ShapedKind::Vector => ty.with_element(self.convert(&s.elem)).into_static(),
            _ => ty.clone().into_static(),
        }
    }

    /// 属性里带的类型也转换（`42 : index` → `42 : i32`）；用于常量
    pub fn convert_attr(&self, a: &Attribute<'_>) -> Attribute<'static> {
        let ty = |t: &Option<Type<'_>>| t.as_ref().map(|t| self.convert(t));
        match a {
            Attribute::Int { lit, ty: t } => Attribute::Int { lit: lit.clone().into_static(), ty: ty(t) },
            Attribute::Float { lit, ty: t } => Attribute::Float { lit: lit.clone().into_static(), ty: ty(t) },
            Attribute::Builtin { name, body, ty: t } => Attribute::Builtin { name: name.clone().into_static(), body: body.clone().into_static(), ty: ty(t) },
            Attribute::Extended { ext, ty: t } => Attribute::Extended { ext: ext.clone().into_static(), ty: ty(t) },
            _ => a.clone().into_static(),
        }
    }
}

/// 类型对不上时插 `builtin.unrealized_conversion_cast`
pub(super) struct Cast;

impl Cast {
    /// `v` 当作 `to` 类型用：类型相同原样返回；`v` 本身是从 `to` 类型转来的，取转换前的值；否则在 `before` 之前插转换
    pub(super) fn to(rw: &mut Rewriter<'_, '_>, v: ValueId, to: &Type<'static>, before: OpId) -> ValueId {
        if *rw.ssa().value_type(v) == *to {
            return v;
        }
        if let Some(c) = rw.def::<UnrealizedConversionCast>(v)
            && let [input] = c.inputs[..]
            && *rw.ssa().value_type(input) == *to
        {
            return input;
        }
        let from = rw.ssa().value_type(v).clone().into_static();
        let c = rw.create(
            &UnrealizedConversionCast {
                inputs: alloc::vec![v],
                input_types: alloc::vec![from],
                outputs: alloc::vec![to.clone()],
                ..Default::default()
            },
            before,
        );
        rw.ssa().result(c, 0)
    }

    /// 源 op 的操作数 `v` 换成转换后的类型
    pub(super) fn operand(rw: &mut Rewriter<'_, '_>, types: &LlvmTypes, v: ValueId, before: OpId) -> ValueId {
        let to = types.convert(rw.ssa().value_type(v));
        Self::to(rw, v, &to, before)
    }

    /// 同上，一组
    pub(super) fn operands(rw: &mut Rewriter<'_, '_>, types: &LlvmTypes, vs: &[ValueId], before: OpId) -> Vec<ValueId> {
        vs.iter().map(|&v| Self::operand(rw, types, v, before)).collect()
    }

    /// 用 `with`（转换后的值）替换 `root` 的各结果并删掉 `root`：类型不同的转回原类型再给还没转换的使用者
    pub(super) fn replace(rw: &mut Rewriter<'_, '_>, root: OpId, with: &[ValueId]) {
        let olds = rw.ssa().results(root).to_vec();
        let mut vs = Vec::with_capacity(with.len());
        for (&old, &new) in olds.iter().zip(with) {
            let ty = rw.ssa().value_type(old).clone().into_static();
            vs.push(Self::to(rw, new, &ty, root));
        }
        rw.replace(root, &vs);
    }

    /// 新建单结果 op `t`（插在 `root` 之前）并用它替换 `root`
    pub(super) fn replace_with<T>(rw: &mut Rewriter<'_, '_>, root: OpId, t: &T) -> bool
    where
        for<'b> T: mlircontext::Op<'b>,
    {
        let n = rw.create(t, root);
        let v = rw.ssa().result(n, 0);
        Self::replace(rw, root, &[v]);
        true
    }

    /// 新建单结果 op `t`（插在 `before` 之前），返回它的结果
    pub(super) fn make<T>(rw: &mut Rewriter<'_, '_>, before: OpId, t: &T) -> ValueId
    where
        for<'b> T: mlircontext::Op<'b>,
    {
        let n = rw.create(t, before);
        rw.ssa().result(n, 0)
    }
}

/// 方言属性改挂到另一个名字下（`#arith.overflow<nsw>` → `#llvm.overflow<nsw>`）；`<none>` 或空为 `None`
pub(super) fn rename_flags(a: &Option<Attribute<'_>>, name: &str) -> Option<Attribute<'static>> {
    let Some(Attribute::Extended { ext, .. }) = a else { return None };
    let body = ext.body.as_deref()?;
    if body.trim_matches(|c| c == '<' || c == '>').trim() == "none" {
        return None;
    }
    Some(Attribute::Extended {
        ext: alloc::boxed::Box::new(Extended {
            name: Str::from(String::from(name)),
            body: Some(Str::from(String::from(body))),
            params: Vec::new(),
        }),
        ty: None,
    })
}

/// 转换 pass 的公共部分：规则表、行为表、源方言
pub(super) struct Lowering {
    rules: RuleTable,
    behaviors: Behaviors,
    sources: &'static [&'static str],
}

impl Lowering {
    pub(super) fn new(rules: RuleTable, sources: &'static [&'static str]) -> Self {
        Self { rules, behaviors: Behaviors::upstream(), sources }
    }

    pub(super) fn rules_mut(&mut self) -> &mut RuleTable {
        &mut self.rules
    }

    /// 对 `root` 内部的每个 op 试一次规则（隔离的子 op 各自一个任务，经 `exec` 并行）；完了还有源方言的 op 就报错
    pub(super) fn run<'a>(&self, pass: &str, cx: PassCx<'_>, ssa: &mut SsaCfg<'a>, root: OpId, exec: &dyn Exec) -> Result<(), PassError> {
        Split::run(pass, cx, ssa, root, exec, &|ssa: &mut SsaCfg<'a>, root: OpId, skip: &[OpId]| {
            for o in Split::ops_within(ssa, root, skip) {
                if !ssa.contains(o) {
                    continue;
                }
                let mut rw = Rewriter::new(ssa, cx.ctx(), cx.dialects(), &self.behaviors);
                self.rules.apply(o, &mut rw);
            }
            self.check(pass, ssa, root, skip)
        })
    }

    fn check(&self, pass: &str, ssa: &SsaCfg<'_>, root: OpId, skip: &[OpId]) -> Result<(), PassError> {
        for o in Split::ops_within(ssa, root, skip) {
            let name = ssa.name(o);
            let ns = name.split_once('.').map_or(name, |(ns, _)| ns);
            if self.sources.contains(&ns) {
                return Err(PassError::new(pass, alloc::format!("`{name}` 没能转换")));
            }
        }
        Ok(())
    }
}

/// 一个转换任务：在 `ssa` 里 `root` 内部做转换；`skip` 里的 op 自己要处理，但它们的内部已由别的任务处理过
pub(super) type Work<'f, 'a> = dyn Fn(&mut SsaCfg<'a>, OpId, &[OpId]) -> Result<(), PassError> + Sync + 'f;

/// 转换的任务拆分：`root` 的直接子 op 中隔离的（`IsIsolatedFromAbove`，如 `func.func`）各自借出成独立的 IR，
/// 一个子 op 一个任务交给 `exec` 并行（子 op 里还有隔离的 op 就再拆）；全部归还后，再在原地处理剩下的部分
/// （隔离子 op 本身与它们之外的 op）。执行器单线程或可拆的不到两个时不借出，原地一次做完。
pub(super) struct Split;

impl Split {
    pub(super) fn run<'a>(pass: &str, cx: PassCx<'_>, ssa: &mut SsaCfg<'a>, root: OpId, exec: &dyn Exec, work: &Work<'_, 'a>) -> Result<(), PassError> {
        let mut units = Vec::new();
        for &r in ssa.regions(root) {
            for &b in ssa.blocks(r) {
                units.extend(ssa.block_ops(b).filter(|&o| !ssa.regions(o).is_empty() && cx.ctx().has_trait(ssa.op(o), Traits::IS_ISOLATED_FROM_ABOVE)));
            }
        }
        if units.len() < 2 || exec.threads() <= 1 {
            return work(ssa, root, &[]);
        }
        let mut lent: Vec<(OpId, SsaCfg<'a>)> = Vec::with_capacity(units.len());
        for &op in &units {
            match ssa.lend(op) {
                Ok(child) => lent.push((op, child)),
                Err(_) => continue,
            }
        }
        let mut results: Vec<Result<(), PassError>> = (0..lent.len()).map(|_| Ok(())).collect();
        let tasks: Vec<Task<'_>> = lent
            .iter_mut()
            .zip(results.iter_mut())
            .map(|((op, child), out)| {
                let op = *op;
                alloc::boxed::Box::new(move || *out = Self::run(pass, cx, child, op, exec, work)) as Task<'_>
            })
            .collect();
        exec.run(tasks);
        let done: Vec<OpId> = lent.iter().map(|(op, _)| *op).collect();
        for (_, child) in lent {
            ssa.unlend(child).map_err(|e| PassError::new(pass, alloc::format!("归还借出的 op 失败：{e:?}")))?;
        }
        results.into_iter().collect::<Result<(), PassError>>()?;
        work(ssa, root, &done)
    }

    /// `root` 内部的 op，先序；`skip` 里的 op 本身算在内，它们内部的不算
    pub(super) fn ops_within(ssa: &SsaCfg<'_>, root: OpId, skip: &[OpId]) -> Vec<OpId> {
        let mut out = Vec::new();
        let mut stack: Vec<OpId> = Vec::new();
        let push_children = |stack: &mut Vec<OpId>, o: OpId| {
            let mut kids = Vec::new();
            for &r in ssa.regions(o) {
                for &b in ssa.blocks(r) {
                    kids.extend(ssa.block_ops(b));
                }
            }
            stack.extend(kids.into_iter().rev());
        };
        push_children(&mut stack, root);
        while let Some(o) = stack.pop() {
            out.push(o);
            if !skip.contains(&o) {
                push_children(&mut stack, o);
            }
        }
        out
    }
}

/// 直接改 SSA 的结构性转换（拆块、挪 region、换终结符）用的小工具：按 op 结构体新建 op，登记的 op 编号由名字查出
pub(super) struct Build<'s, 'a> {
    pub(super) ssa: &'s mut SsaCfg<'a>,
    dialects: &'s Dialects,
}

impl<'s, 'a> Build<'s, 'a> {
    pub(super) fn new(ssa: &'s mut SsaCfg<'a>, dialects: &'s Dialects) -> Self {
        Self { ssa, dialects }
    }

    /// 在 `at` 处新建 op `t`（region 是新建的空 region）
    pub(super) fn op<T: Op<'a>>(&mut self, t: &T, at: At) -> OpId {
        let name = alloc::format!("{}.{}", T::DIALECT, T::NAME);
        let mut st = t.state();
        st.kind = self.dialects.kind_of(&name);
        let op = self.ssa.create(name, st);
        self.ssa.insert(op, at);
        op
    }

    /// 同上，返回第一个结果
    pub(super) fn value<T: Op<'a>>(&mut self, t: &T, at: At) -> ValueId {
        let op = self.op(t, at);
        self.ssa.result(op, 0)
    }

    /// 值的类型（'static 副本）
    pub(super) fn ty(&self, v: ValueId) -> Type<'static> {
        self.ssa.value_type(v).clone().into_static()
    }

    /// 块 `b` 在它所在 region 里的位置
    pub(super) fn index_of(&self, b: BlockId) -> usize {
        let r = self.ssa.block_parent(b).expect("块在 region 里");
        self.ssa.blocks(r).iter().position(|&x| x == b).expect("块在它的 region 里")
    }

    /// 把 region 的块依次挪到块 `before` 之前，返回挪过去的块
    pub(super) fn move_region_before(&mut self, region: mlircontext::RegionId, before: BlockId) -> Vec<BlockId> {
        let blocks = self.ssa.blocks(region).to_vec();
        let r = self.ssa.block_parent(before).expect("块在 region 里");
        for &b in &blocks {
            let i = self.index_of(before);
            self.ssa.move_block(b, r, i);
        }
        blocks
    }

    /// `v` 当作 `to` 类型用：类型相同原样返回；`v` 是从 `to` 类型转来的，取转换前的值；否则在 `at` 插转换
    pub(super) fn cast_to(&mut self, v: ValueId, to: &Type<'static>, at: At) -> ValueId {
        if *self.ssa.value_type(v) == *to {
            return v;
        }
        if let Some(d) = self.ssa.defining_op(v)
            && let Some(c) = self.ssa.get::<UnrealizedConversionCast>(d)
            && let [input] = c.inputs[..]
            && *self.ssa.value_type(input) == *to
        {
            return input;
        }
        self.value(&UnrealizedConversionCast { inputs: alloc::vec![v], outputs: alloc::vec![to.clone()], ..Default::default() }, at)
    }

    /// 块参数 `a` 原地改成类型 `to`；已有的使用者经块开头的转换拿回原类型
    pub(super) fn retype_arg(&mut self, a: ValueId, to: Type<'static>) {
        let old = self.ty(a);
        if old == to {
            return;
        }
        let blk = match self.ssa.def(a) {
            mlirformat::Def::Arg(b, _) => b,
            _ => return,
        };
        self.ssa.set_value_type(a, to);
        if !self.ssa.has_uses(a) {
            return;
        }
        let c = self.op(&UnrealizedConversionCast { inputs: alloc::vec![a], outputs: alloc::vec![old], ..Default::default() }, At::Start(blk));
        let back = self.ssa.result(c, 0);
        self.ssa.replace_uses_if(a, back, |u| u.op != c);
    }

    /// 从 `op` 起拆出后半个块（`op` 在新块开头）；`op` 的结果改成新块的参数
    pub(super) fn split_at(&mut self, op: OpId) -> BlockId {
        let cont = self.ssa.split_block(op);
        for r in self.ssa.results(op).to_vec() {
            let ty = self.ssa.value_type(r).clone();
            let a = self.ssa.add_arg(cont, ty, None);
            self.ssa.replace_all_uses(r, a);
        }
        cont
    }
}
