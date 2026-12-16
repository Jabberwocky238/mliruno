//! 汇编 / 机器码整段读入共用的控制流状态（SPEC 6.9）：
//! 当前块、"寄存器单元 → 当前值"、各块的 live-in 块参数与末尾状态；读完后做不动点传播，
//! 把各条边上目标块参数对应的值填进跳转 op 的 successor operand。

use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{BlockId, OpId, OperationState, Part, RegionId, Traits, Type, ValueId};

use crate::{At, Dialects, ParseError, SsaCfg};

/// 读入中的控制流状态。
#[derive(Debug)]
pub(crate) struct Flow {
    /// 块所在的 region（单条指令读入时没有）
    region: Option<RegionId>,
    block: BlockId,
    current: BTreeMap<u32, ValueId>,
    /// 本条指令的结果依次写哪些寄存器单元（`None`：该结果不写寄存器）
    defs: Vec<Option<u32>>,
    /// 各块按块参数次序的 live-in：（寄存器单元，块参数）
    ins: BTreeMap<BlockId, Vec<(u32, ValueId)>>,
    /// 读完的块末尾的"寄存器单元 → 值"
    outs: BTreeMap<BlockId, BTreeMap<u32, ValueId>>,
    /// 布局上的下一块（落空目标）：先被引用、还没开始读
    next: Option<BlockId>,
}

impl Flow {
    pub(crate) fn new(block: BlockId, region: Option<RegionId>) -> Self {
        Self { region, block, current: BTreeMap::new(), defs: Vec::new(), ins: BTreeMap::new(), outs: BTreeMap::new(), next: None }
    }

    pub(crate) fn block(&self) -> BlockId {
        self.block
    }

    /// 读寄存器单元 `unit`：单元已有值就用它（读的位宽由 op 自己决定，SPEC 6.7），
    /// 否则以类型 `ty` 给当前块引入一个块参数（live-in）。
    pub(crate) fn read<'a>(&mut self, ssa: &mut SsaCfg<'a>, unit: u32, ty: Type<'a>) -> ValueId {
        if let Some(&v) = self.current.get(&unit) {
            return v;
        }
        let h_ty = ssa.interners().legacy_ty(&ty);
        let v = ssa.block_mut(self.block).add_arg(h_ty, None);
        self.ins.entry(self.block).or_default().push((unit, v));
        self.current.insert(unit, v);
        v
    }

    pub(crate) fn def(&mut self, unit: Option<u32>) {
        self.defs.push(unit);
    }

    /// 开始读一条新指令
    pub(crate) fn begin(&mut self) {
        self.defs.clear();
    }

    /// op 建好后：它的结果成为所写寄存器的当前值
    pub(crate) fn commit(&mut self, ssa: &SsaCfg<'_>, op: OpId) {
        for (i, unit) in self.defs.drain(..).enumerate() {
            if let Some(unit) = unit {
                self.current.insert(unit, ssa.op(op).result(i));
            }
        }
    }

    /// 布局上的下一块：没有就新建（尚未放进 region）
    pub(crate) fn next_block(&mut self, ssa: &mut SsaCfg<'_>) -> BlockId {
        *self.next.get_or_insert_with(|| ssa.create_block())
    }

    /// 当前块最后一个 op 是终结 op
    fn ends_with_terminator(&self, ssa: &SsaCfg<'_>, dialects: &Dialects) -> bool {
        ssa.block(self.block).last_op()
            .and_then(|op| dialects.entry(ssa.op(op).data()))
            .is_some_and(|e| e.traits.contains(&Traits::IS_TERMINATOR))
    }

    /// 下一条指令前调用：当前块已以终结 op 结束时，开始布局上的下一块
    pub(crate) fn before_op(&mut self, ssa: &mut SsaCfg<'_>, dialects: &Dialects, ns: &str) -> Result<(), String> {
        if self.ends_with_terminator(ssa, dialects) {
            let b = self.next_block(ssa);
            self.enter(ssa, dialects, ns, b)?;
        }
        Ok(())
    }

    /// 从块 `b` 开始读（标签处）。返回实际使用的块：当前块还是空的，就把 `b` 并进当前块。
    ///
    /// 已被引用的落空目标并入 `b`；当前块没以终结 op 结束时补一个 `<ns>.fallthrough` 落到 `b`。
    pub(crate) fn enter(&mut self, ssa: &mut SsaCfg<'_>, dialects: &Dialects, ns: &str, b: BlockId) -> Result<BlockId, String> {
        let region = self.region.ok_or("单条指令的读入不能有标签")?;
        if let Some(n) = self.next.take()
            && n != b
        {
            ssa.block_mut(n).replace_all_uses(b);
            ssa.block_mut(n).erase();
        }
        if b == self.block {
            return Ok(b);
        }
        if ssa.block(self.block).first_op().is_none() && ssa.block(self.block).args().is_empty() {
            ssa.block_mut(b).replace_all_uses(self.block);
            ssa.block_mut(b).erase();
            return Ok(self.block);
        }
        if !self.ends_with_terminator(ssa, dialects) {
            let name = alloc::format!("{ns}.fallthrough");
            let kind = dialects.kind_of(&name).ok_or_else(|| alloc::format!("方言 {ns} 没有 `{name}`，块不能落空"))?;
            let state = OperationState { kind: Some(kind), ..OperationState::default() }.operands([]).successor(b);
            let op = ssa.create(name, state);
            ssa.op_mut(op).insert(At::End(self.block));
        }
        self.outs.insert(self.block, core::mem::take(&mut self.current));
        ssa.block_mut(b).move_to(region, usize::MAX);
        self.block = b;
        Ok(b)
    }

    /// 读完：已被引用的落空目标放到末尾，然后传播 live-in、填 successor operand
    pub(crate) fn finish(mut self, ssa: &mut SsaCfg<'_>, at: usize) -> Result<(), ParseError> {
        let Some(region) = self.region else { return Ok(()) };
        if let Some(n) = self.next.take() {
            ssa.block_mut(n).move_to(region, usize::MAX);
        }
        self.outs.insert(self.block, core::mem::take(&mut self.current));
        // 边：（前驱，跳转 op，第几个 successor，目标块）
        let mut edges = Vec::new();
        for &b in ssa.region(region).blocks() {
            for op in ssa.block(b).ops() {
                for (j, &s) in ssa.op(op).successors().iter().enumerate() {
                    edges.push((b, op, j, s));
                }
            }
        }
        loop {
            let mut changed = false;
            for &(p, _, _, s) in &edges {
                let need: Vec<(u32, ValueId)> = self.ins.get(&s).cloned().unwrap_or_default();
                for (unit, arg) in need {
                    if self.outs.get(&p).is_some_and(|o| o.contains_key(&unit)) {
                        continue;
                    }
                    let ty = ssa.value(arg).ty().clone();
                    let h_ty = ssa.interners().legacy_ty(&ty);
                    let v = ssa.block_mut(p).add_arg(h_ty, None);
                    self.ins.entry(p).or_default().push((unit, v));
                    self.outs.entry(p).or_default().insert(unit, v);
                    changed = true;
                }
            }
            if !changed {
                break;
            }
        }
        // successor operand：跳转 op 的最后 n 个 operand 分组依次对应它的 n 个 successor（SPEC 6.9）
        for (p, op, j, s) in edges {
            let vals: Vec<ValueId> = self.ins.get(&s).map_or(Vec::new(), |ins| ins.iter().map(|(u, _)| self.outs[&p][u]).collect());
            let (groups, n) = (ssa.op(op).data().group_sizes(Part::Operands).len(), ssa.op(op).successors().len());
            if groups < n {
                return Err(ParseError::new(at, alloc::format!("`{}` 缺少 successor operand 分组", &**ssa.op(op).data().name())));
            }
            ssa.op_mut(op).set_operand_group(groups - n + j, &vals);
        }
        Ok(())
    }
}
