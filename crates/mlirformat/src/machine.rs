//! 机器方言（aarch64、riscv …）的字段类型（SPEC 6.8.1）：寄存器 [`Reg`]、整数与限定范围的立即数，汇编、机器码共用。
//!
//! 寄存器放在值的类型上（SPEC 6.7），op 结构体里的寄存器结果字段就是它，就地与类型句柄互转。非寄存器操作数的读写接口在
//! 各自的模式里：汇编 [`AsmValue`]、机器码 [`McBits`]。
//!
//! 限定范围的立即数字段类型：机器 op 的 `asmfmt` / `mcfmt` 与 IR 读入时都查范围。
//!
//! 各类型给出 `new`（不在范围里为 `None`）、`bad`（报错的话）与机器码的编法 [`McBits`]，汇编与 IR 的读写共用 [`ranged`]。
//!
//! 汇编 / 机器码整段读入共用的控制流状态（SPEC 6.9）：
//! 当前块、"寄存器单元 → 当前值"、各块的 live-in 块参数与末尾状态；读完后做不动点传播，
//! 把各条边上目标块参数对应的值填进跳转 op 的 successor operand。
//!
//! 调用约定：实参、返回值放在哪。[`ABI`] 是通用接口；各标准约定是实现它的结构体，放在所属目标的方言里（riscv 的
//! `RiscvPsabi`、aarch64 的 `Aapcs64` / `DarwinArm64`、x86 的 `SysV64`）。
//!
//! 只回答位置，不生成 IR：值先按寄存器类拆成部分（[`AbiClass`]，两倍寄存器宽的整数是两个部分），约定给每个部分一个
//! 位置（[`AbiLoc`]）。寄存器用硬件编号（riscv 的 `a0` 是 10、x86-64 的 `rdi` 是 7、aarch64 的 `x0` 是 0），由各目标
//! 换成自己的寄存器类型。
//!
//! x86 SDM 形式 op 的编码表：注册表、各游标 / 打印器都带着它，但只有 x86 方言会登记。
//! 没开 `dialect-x86` 时换成造不出来的空类型，公共部分照旧编译。

use alloc::format;
use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{At, Attr, AttrData, BlockId, Interners, OpId, Operation, Part, RegionId, Slot, StaticSingleAssignment, Traits, Ty, ValueId};

use crate::{ApInt, AsmCursor, AsmValue, Cursor, Dialects, McBits, ParseError, PrintError, Printer, PropValue};

/// 寄存器类型：`!aarch64.x<5>`、`!riscv.x<10>` 这类值类型在 Rust 里的样子。
pub trait Reg: Sized + Copy + Default {
    /// 从值的类型读；不是本类寄存器为 `Err`
    fn from_type(itn: &Interners, t: Ty) -> Result<Self, ()>;

    /// 寄存器类型的驻留句柄
    fn ty(self, itn: &Interners) -> Ty;

    /// 汇编名；虚拟寄存器为 `None`
    fn asm_name(&self) -> Option<String>;

    /// 从汇编名读
    fn from_asm(s: &str) -> Option<Self>;

    /// 物理编号；虚拟寄存器为 `None`
    fn num(&self) -> Option<u32>;

    /// 换成物理编号 `n`（保留宽度等其余信息）；`n` 不合法为 `None`
    fn with_num(self, n: u32) -> Option<Self>;

    /// 读它时的寄存器单元（解析时跟踪"单元 → 当前值"）
    fn unit(&self) -> u32;

    /// 写它时的寄存器单元；`None`：写了等于丢弃（零寄存器）
    fn def_unit(&self) -> Option<u32>;

    /// 值 `v` 的寄存器（取自它的类型）；`op` 用于报错
    fn of_value(ssa: &StaticSingleAssignment<'_>, v: ValueId, op: &str) -> Result<Self, PrintError> {
        let (itn, ty) = (ssa.cfg().interners(), ssa.value(v).ty());
        Self::from_type(itn, ty).map_err(|()| PrintError::new(format!("{op}: 操作数类型 {} 不是该类寄存器", Printer::type_text(itn, ty))))
    }

    /// 汇编名；虚拟寄存器报错
    fn name_in(&self, op: &str) -> Result<String, PrintError> {
        self.asm_name().ok_or_else(|| PrintError::new(format!("{op}: 虚拟寄存器尚未分配")))
    }

    /// 物理编号；虚拟寄存器报错
    fn num_in(&self, op: &str) -> Result<i64, PrintError> {
        self.num().map(i64::from).ok_or_else(|| PrintError::new(format!("{op}: 虚拟寄存器尚未分配")))
    }
}

/// 条件隐式寄存器 operand 的条件：op 宏 `#[dtype(reg = R, when = f)]` 的字段 `f` 的类型实现它。
/// 为真时 op 隐式读寄存器 `R`（读汇编 / 机器码时接上它的当前值），为假时没有这个 operand。
/// 例如 riscv 浮点 op 的舍入模式为 `dyn` 时隐式读 `frm`（同 LLVM）。
pub trait ImpliesReg {
    fn implies_reg(&self) -> bool;
}

impl ImpliesReg for bool {
    fn implies_reg(&self) -> bool {
        *self
    }
}

macro_rules! int_value {
    ($($t:ty => $signed:expr),*) => {$(
        impl AsmValue for $t {
            fn asm_print(&self) -> Result<String, PrintError> {
                Ok(format!("{self}"))
            }

            fn asm_parse(p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
                let v = p.int()?;
                <$t>::try_from(v).or_else(|_| p.err(format!("{v} 超出 {} 的范围", stringify!($t))))
            }
        }

        impl McBits for $t {
            const SIGNED: bool = $signed;

            fn to_bits(&self) -> Option<i64> {
                Some(*self as i64)
            }

            fn from_bits(v: i64) -> Option<Self> {
                Some(v as $t)
            }
        }

        impl PropValue for $t {
            fn from_attr(itn: &Interners, a: Option<Attr>, _: &Slot) -> Result<Self, ()> {
                let Some(a) = a else { return Ok(0) };
                if !matches!(itn.attr_data(a), AttrData::Int { .. } | AttrData::WideInt { .. }) {
                    return Err(());
                }
                // 按自带类型（不带类型时按 i64）读，再按本类型的符号取值
                let i = ApInt::own(itn, a).or_else(|| ApInt::of_attr(itn, a, Ty::I64)).ok_or(())?;
                <$t>::try_from(if $signed { i.signed() } else { i.unsigned() as i128 }).map_err(|_| ())
            }

            fn to_attr(&self, itn: &Interners, spec: &Slot) -> Option<Attr> {
                // 带上类型（缺省 i64，同读入不带类型的数）：打印后再读回来是同一个属性
                Some(itn.attr(AttrData::int(*self as i128, Some(spec.int_type(itn).unwrap_or(Ty::I64)))))
            }

            fn parse(p: &mut Cursor<'_, '_>, _: &Slot) -> Result<Self, ParseError> {
                let neg = p.eat("-");
                let v: i128 = p.number()?;
                let v = if neg { -v } else { v };
                <$t>::try_from(v).or_else(|_| p.err(format!("{v} 超出 {} 的范围", stringify!($t))))
            }

            fn print(&self, _: &Interners, _: &Slot) -> String {
                format!("{self}")
            }

            fn present(&self, _: &Interners, _: &Slot) -> bool {
                *self != 0
            }

            fn absent(_: &Interners, _: &Slot) -> Self {
                0
            }

            fn ahead(p: &mut Cursor<'_, '_>, _: &Slot) -> bool {
                p.ws();
                p.peek().is_some_and(|c| c.is_ascii_digit() || c == b'-')
            }
        }
    )*};
}

int_value!(u8 => false, u16 => false, u32 => false, u64 => false, i8 => true, i16 => true, i32 => true, i64 => true);

// ---- 限定范围的立即数字段类型 ----

/// `ranged!([常量参数] 类型, 里面的整数类型, 可选组缺席时的值)`：汇编与 IR 的读写，读入时经 `new` 查范围
macro_rules! ranged {
    ([$($g:tt)*] $t:ty, $int:ty, $absent:literal) => {
        impl<$($g)*> AsmValue for $t {
            fn asm_print(&self) -> Result<String, PrintError> {
                self.0.asm_print()
            }

            fn asm_parse(p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
                let v = p.int()?;
                i64::try_from(v).ok().and_then(Self::new).map_or_else(|| p.err(Self::bad(v)), Ok)
            }
        }

        impl<$($g)*> PropValue for $t {
            fn from_attr(itn: &Interners, a: Option<Attr>, spec: &Slot) -> Result<Self, ()> {
                Self::new(<$int as PropValue>::from_attr(itn, a, spec)?.into()).ok_or(())
            }

            fn to_attr(&self, itn: &Interners, spec: &Slot) -> Option<Attr> {
                self.0.to_attr(itn, spec)
            }

            fn parse(p: &mut Cursor<'_, '_>, spec: &Slot) -> Result<Self, ParseError> {
                let v = <$int as PropValue>::parse(p, spec)?;
                Self::new(v.into()).map_or_else(|| p.err(Self::bad(v.into())), Ok)
            }

            fn print(&self, itn: &Interners, spec: &Slot) -> String {
                self.0.print(itn, spec)
            }

            fn present(&self, itn: &Interners, spec: &Slot) -> bool {
                self.0.present(itn, spec)
            }

            fn absent(_: &Interners, _: &Slot) -> Self {
                Self($absent)
            }

            fn ahead(p: &mut Cursor<'_, '_>, spec: &Slot) -> bool {
                <$int as PropValue>::ahead(p, spec)
            }
        }
    };
}

/// `LO..=HI` 里 `STEP` 的倍数；`NZ`：不能为 0（为 0 的编码是保留或提示）
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ImmIn<const LO: i64, const HI: i64, const STEP: i64 = 1, const NZ: bool = false>(pub i64);

ranged!([const LO: i64, const HI: i64, const STEP: i64, const NZ: bool] ImmIn<LO, HI, STEP, NZ>, i64, 0);

impl<const LO: i64, const HI: i64, const STEP: i64, const NZ: bool> ImmIn<LO, HI, STEP, NZ> {
    /// 不在范围里则 `None`
    pub fn new(v: i64) -> Option<Self> {
        ((LO..=HI).contains(&v) && v % STEP == 0 && !(NZ && v == 0)).then_some(Self(v))
    }

    fn bad(v: i128) -> String {
        format!("{v} 不是 {LO}..={HI} 里 {STEP} 的{}倍数", if NZ { "非零" } else { "" })
    }
}

impl<const LO: i64, const HI: i64, const STEP: i64, const NZ: bool> McBits for ImmIn<LO, HI, STEP, NZ> {
    const SIGNED: bool = LO < 0;

    fn to_bits(&self) -> Option<i64> {
        Self::new(self.0).map(|v| v.0)
    }

    fn from_bits(v: i64) -> Option<Self> {
        Self::new(v)
    }
}

/// `N` 位无符号立即数
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct UImm<const N: u32>(pub u32);

ranged!([const N: u32] UImm<N>, u32, 0);

impl<const N: u32> UImm<N> {
    fn new(v: i64) -> Option<Self> {
        (0..1i64 << N).contains(&v).then_some(Self(v as u32))
    }

    fn bad(v: i128) -> String {
        format!("{v} 超出 {N} 位无符号数的范围")
    }
}

impl<const N: u32> McBits for UImm<N> {
    const SIGNED: bool = false;

    fn to_bits(&self) -> Option<i64> {
        Some(i64::from(self.0))
    }

    fn from_bits(v: i64) -> Option<Self> {
        Some(Self(v as u32))
    }
}

/// 右移的移位量 `1..=L`（`L` 为道宽）：编码成 `L - n`（NEON 移位立即数 `immh:immb = 2L - n` 的低位，高位是道宽的前缀，在 op 上）
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RShift<const L: u32>(pub u32);

ranged!([const L: u32] RShift<L>, u32, 1);

impl<const L: u32> RShift<L> {
    fn new(v: i64) -> Option<Self> {
        (1..=i64::from(L)).contains(&v).then_some(Self(v as u32))
    }

    fn bad(v: i128) -> String {
        format!("{v} 不在 1..={L} 里")
    }
}

impl<const L: u32> McBits for RShift<L> {
    const SIGNED: bool = false;

    fn to_bits(&self) -> Option<i64> {
        Self::new(self.0.into()).map(|n| i64::from(L - n.0))
    }

    fn from_bits(v: i64) -> Option<Self> {
        Self::new(i64::from(L) - v)
    }
}

/// 成对存取的字节偏移：编码成按 `S` 字节缩放的 7 位有符号数（`ldp q, q, [x, #imm]` 的 `imm7 × 16`），即 `S` 的倍数、
/// `-64 * S..=63 * S`
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PairOff<const S: i64>(pub i64);

ranged!([const S: i64] PairOff<S>, i64, 0);

impl<const S: i64> PairOff<S> {
    /// 放得进编码
    pub fn fits(v: i64) -> bool {
        v % S == 0 && (-64..=63).contains(&(v / S))
    }

    fn new(v: i64) -> Option<Self> {
        Self::fits(v).then_some(Self(v))
    }

    fn bad(v: i128) -> String {
        format!("{v} 不是 {S} 的倍数或不在 {}..={} 里", -64 * S, 63 * S)
    }
}

impl<const S: i64> McBits for PairOff<S> {
    const SIGNED: bool = true;

    fn to_bits(&self) -> Option<i64> {
        Self::new(self.0).map(|v| v.0 / S)
    }

    fn from_bits(v: i64) -> Option<Self> {
        Self::new(v * S)
    }
}

// ---- 汇编 / 机器码整段读入共用的控制流状态 ----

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
    pub(crate) fn read(&mut self, ssa: &mut StaticSingleAssignment<'_>, unit: u32, ty: Ty) -> ValueId {
        if let Some(&v) = self.current.get(&unit) {
            return v;
        }
        let v = ssa.block_mut(self.block).add_arg(ty, None);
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
    pub(crate) fn commit(&mut self, ssa: &StaticSingleAssignment<'_>, op: OpId) {
        for (i, unit) in self.defs.drain(..).enumerate() {
            if let Some(unit) = unit {
                self.current.insert(unit, ssa.op(op).results()[i]);
            }
        }
    }

    /// 布局上的下一块：没有就新建（尚未放进 region）
    pub(crate) fn next_block(&mut self, ssa: &mut StaticSingleAssignment<'_>) -> BlockId {
        *self.next.get_or_insert_with(|| ssa.create_block())
    }

    /// 当前块最后一个 op 是终结 op
    fn ends_with_terminator(&self, ssa: &StaticSingleAssignment<'_>, dialects: &Dialects) -> bool {
        ssa.block(self.block).last_op()
            .and_then(|op| dialects.entry(ssa.cfg().interners(), ssa.op(op).data()))
            .is_some_and(|e| e.traits.contains(&Traits::IS_TERMINATOR))
    }

    /// 下一条指令前调用：当前块已以终结 op 结束时，开始布局上的下一块
    pub(crate) fn before_op(&mut self, ssa: &mut StaticSingleAssignment<'_>, dialects: &Dialects, ns: &str) -> Result<(), String> {
        if self.ends_with_terminator(ssa, dialects) {
            let b = self.next_block(ssa);
            self.enter(ssa, dialects, ns, b)?;
        }
        Ok(())
    }

    /// 从块 `b` 开始读（标签处）。返回实际使用的块：当前块还是空的，就把 `b` 并进当前块。
    ///
    /// 已被引用的落空目标并入 `b`；当前块没以终结 op 结束时补一个 `<ns>.fallthrough` 落到 `b`。
    pub(crate) fn enter(&mut self, ssa: &mut StaticSingleAssignment<'_>, dialects: &Dialects, ns: &str, b: BlockId) -> Result<BlockId, String> {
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
            let mut state = Operation::new(ssa.cfg().interners().sym(&name)).with_operands([]).with_successor(b);
            dialects.stamp_as(ssa.cfg().interners(), &mut state, Some(kind));
            let op = ssa.create(state);
            ssa.op_mut(op).insert(At::End(self.block));
        }
        self.outs.insert(self.block, core::mem::take(&mut self.current));
        ssa.block_mut(b).move_to(region, usize::MAX);
        self.block = b;
        Ok(b)
    }

    /// 读完：已被引用的落空目标放到末尾，然后传播 live-in、填 successor operand
    pub(crate) fn finish(mut self, ssa: &mut StaticSingleAssignment<'_>, at: usize) -> Result<(), ParseError> {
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
                    let ty = ssa.value(arg).ty();
                    let v = ssa.block_mut(p).add_arg(ty, None);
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
                return Err(ParseError::new(at, alloc::format!("`{}` 缺少 successor operand 分组", ssa.op(op).name())));
            }
            ssa.op_mut(op).set_operand_group(groups - n + j, &vals);
        }
        Ok(())
    }
}

/// 汇编、机器码两种游标共有的方法：机器模式、x86 编码表、寄存器状态
macro_rules! flow_cursor {
    ($t:ident) => {
        impl $t<'_> {
            /// 方言的机器模式（[`Dialect::mode`](crate::Dialect::mode)）
            pub fn mode(&self) -> u32 {
                self.mode
            }

            /// 当前 op 的 x86 编码表
            #[cfg(feature = "dialect-x86")]
            pub(crate) fn sdm(&self) -> Option<alloc::sync::Arc<$crate::machine::SdmTable>> {
                self.sdm.clone()
            }

            /// 设当前 op 的 x86 编码表（分派时；单测取注册的表设上）
            pub(crate) fn set_sdm(&mut self, t: Option<alloc::sync::Arc<$crate::machine::SdmTable>>) {
                self.sdm = t;
            }

            pub fn pos(&self) -> usize {
                self.pos
            }

            pub fn err<T>(&self, msg: impl Into<alloc::string::String>) -> Result<T, $crate::ParseError> {
                Err($crate::ParseError::new(self.pos, msg))
            }

            /// 当前读到的块（op 要插进的块）：一条指令要附带建别的 op（如立即数伪 op）时插在这里，排在指令之前
            pub fn block(&self) -> mlircontext::BlockId {
                self.flow.block()
            }

            /// 读寄存器单元 `unit`（类型 `ty`）的当前值
            pub fn read_reg(&mut self, ssa: &mut mlircontext::StaticSingleAssignment<'_>, unit: u32, ty: mlircontext::Ty) -> mlircontext::ValueId {
                self.flow.read(ssa, unit, ty)
            }

            /// 本条指令的下一个结果写寄存器单元 `unit`（`None`：不写寄存器）
            pub fn def_reg(&mut self, unit: Option<u32>) {
                self.flow.def(unit);
            }

            /// op 建好后调用：登记它的结果为所写寄存器的当前值
            pub fn commit(&mut self, ssa: &mlircontext::StaticSingleAssignment<'_>, op: mlircontext::OpId) {
                self.flow.commit(ssa, op);
            }
        }
    };
}
pub(crate) use flow_cursor;

// ---- 调用约定 ----

/// 值的一个部分占哪类寄存器
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AbiClass {
    /// 整数 / 指针，位宽（不超过寄存器宽；两倍宽的整数拆成两个部分）
    Int(u32),
    /// 半精度（`f16` / `bf16`）
    Half,
    /// 单精度
    F32,
    /// 双精度
    F64,
    /// 向量寄存器里的向量，共多少位
    Vec(u32),
}

/// 值的一个部分放在哪
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AbiLoc {
    /// 整数寄存器（硬件编号）；浮点部分放在这里时按位放
    Gpr(u8),
    /// 浮点 / 向量寄存器（硬件编号）
    Fpr(u8),
    /// 栈上：调用时栈指针起的字节偏移
    Stack(i64),
}

/// 一次调用（或一个函数的入口）里约定要知道的事
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct AbiCall {
    /// 变参调用：固定参数的个数（下标不小于它的是变参）；`None` 是非变参
    pub fixed: Option<usize>,
    /// 第一个实参是放结果的地址（`sret`）
    pub sret: bool,
}

/// 实参的分配结果
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct AbiArgs {
    /// 各实参各部分的位置，同输入一一对应（RV32 按整数传的 `f64` 一个部分占两个位置）
    pub locs: Vec<Vec<AbiLoc>>,
    /// 用掉的整数参数寄存器个数
    pub gprs: u8,
    /// 栈上实参占的字节数
    pub stack: i64,
}

/// 调用约定
pub trait ABI: Copy + Default {
    /// 整数参数寄存器的个数
    const GPR_ARGS: u8;
    /// 窄整数的实参与返回值由产生它的一方按 `zeroext` / `signext` 扩展到 32 位（Apple arm64）；否则高位不定，
    /// 使用方自己扩展
    const EXTENDS_NARROW: bool = false;

    /// 第 `i` 个整数参数寄存器（`i` < [`Self::GPR_ARGS`]）的硬件编号
    fn gpr_arg(self, i: u8) -> u8;
    /// 各实参（`vals[i]` 是第 i 个实参的各部分）的位置；放不下为 `None`
    fn args(self, vals: &[Vec<AbiClass>], call: AbiCall) -> Option<AbiArgs>;
    /// 各返回值（同 [`Self::args`] 的分法）的位置，只用返回值寄存器；放不下为 `None`（调用方改用 `sret`）
    fn rets(self, vals: &[Vec<AbiClass>]) -> Option<Vec<Vec<AbiLoc>>>;
}

impl AbiArgs {
    /// 栈上实参区往上再放一个 `size` 字节、按 `align` 对齐的实参，返回它的偏移
    pub fn push_stack(&mut self, size: i64, align: i64) -> i64 {
        self.stack = (self.stack + align - 1) / align * align + size;
        self.stack - size
    }
}

// ---- x86 SDM 形式 op 的编码表 ----

#[cfg(feature = "dialect-x86")]
pub use crate::dialects::x86::SdmSrc;
#[cfg(feature = "dialect-x86")]
pub(crate) use crate::dialects::x86::SdmTable;

#[cfg(not(feature = "dialect-x86"))]
pub use absent::SdmSrc;
#[cfg(not(feature = "dialect-x86"))]
pub(crate) use absent::SdmTable;

#[cfg(not(feature = "dialect-x86"))]
mod absent {
    use alloc::string::String;
    use alloc::vec::Vec;

    /// 造不出来（`never` 没有值）；字段同 x86 方言的编码表里注册表读的那两项
    #[derive(Debug)]
    pub(crate) struct SdmTable {
        pub(crate) mnemonics: Vec<String>,
        pub(crate) patterns: Vec<(u64, u64)>,
        #[allow(dead_code)]
        never: core::convert::Infallible,
    }

    /// 造不出来
    #[derive(Debug, Clone, Copy)]
    pub enum SdmSrc {}

    impl SdmSrc {
        pub(crate) fn parse(&self) -> Result<SdmTable, String> {
            match *self {}
        }
    }
}
