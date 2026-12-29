use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Context, Interners, OpId, Operation, ValueId};

use crate::{Cursor, ParseError, Printer, SsaCfg, VerifyMsg};

/// IR 文字模式的解析：从游标读出本结构体（op 读的是名字之后的 custom 形式）。
///
/// 读到的值、region、块参数通过 `ssa` 建立；名字作用域与文本位置在游标里。没有 custom 形式的 op 用缺省实现（一律报错）。
pub trait IRParse<'a> {
    fn ir_parse(ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError>
    where
        Self: Sized,
    {
        let _ = (ctx, ssa);
        p.err("the op has no custom assembly form")
    }
}

/// IR 文字模式的打印。可做成 `dyn`。
///
/// op 打印的是名字之后的 custom 形式（含开头的空格，没有内容则为空串）；值的名字、region 由打印器给出。
pub trait IRPrint {
    /// 打印 custom 形式（[`IRPrint::ir_print`]）；没有 custom 形式的为 `None`：一律写通用格式，注册表不为打印物化结构体
    const PRINT: Option<PrintFn<Self>> = Some(Self::ir_print);
    /// custom 形式下结果的名字（MLIR 的 `getAsmResultNames`）：每个结果一项，`None` 用编号。不起名字的 op 为 `None`
    const RESULT_NAMES: Option<ResultNamesFn<Self>> = None;
    /// custom 形式下第 `region` 个 region 入口块参数的名字（MLIR 的 `getAsmBlockArgumentNames`）：每个参数一项，`None` 用 `%argN`
    const ARG_NAMES: Option<ArgNamesFn<Self>> = None;
    /// custom 形式下第 `region` 个 region 入口块的前几个参数与这些值同名（MLIR 的 `shadowRegionArgs`：照抄名字，不另起、
    /// 不去重）；空表为不遮蔽。读入时对应的 region 须隔离（`IsIsolatedFromAbove`），才能重新定义同名的值
    const SHADOW_ARGS: Option<ShadowArgsFn<Self>> = None;

    /// 没有 custom 形式的（[`Self::PRINT`] 为 `None`）用缺省实现
    fn ir_print(&self, ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        let _ = (ctx, ssa, p);
        String::new()
    }
}

/// [`IRPrint::PRINT`] 钩子
pub type PrintFn<T> = fn(&T, &Context, &SsaCfg<'_>, &Printer<'_>) -> String;
/// [`IRPrint::RESULT_NAMES`] 钩子
pub type ResultNamesFn<T> = fn(&T, &SsaCfg<'_>) -> Vec<Option<String>>;
/// [`IRPrint::ARG_NAMES`] 钩子（第二个参数是 region 编号）
pub type ArgNamesFn<T> = fn(&T, &SsaCfg<'_>, usize) -> Vec<Option<String>>;
/// [`IRPrint::SHADOW_ARGS`] 钩子（第二个参数是 region 编号）
pub type ShadowArgsFn<T> = fn(&T, &SsaCfg<'_>, usize) -> Vec<ValueId>;

/// op 自己的约束（SPEC 6.4）：`#[mlir::op(.., traits(..))]` 的约束项由宏生成实现，没有约束项的为空实现；
/// 不经宏、手写读写的 op 写一行空实现。跨 op 的全局约束（支配、符号引用）不在这里（mlirpass 的 `Verifier`）。
///
/// 不自动跑，需要时调用；`op` 是 `self` 在 `ssa` 里的 id。报错的文字不带 op 名（调用方加 `'<op 名>' op ` 前缀）。
pub trait IRVerify {
    /// op 自己的约束：宏按约束项生成；没有约束项的为 `None`，注册表不为它实例化包装（只查能否转成结构体）
    const VERIFY: Option<VerifyFn<Self>> = None;
    /// 读入通用格式时的 property 转换（上游 `setPropertiesFromAttr`）：`<{..}>` 里每项先转成字段的类型，转不成报
    /// "Invalid attribute `x` in property conversion: <属性>"；再按属性约束项查存储类（报错同）。宏生成；
    /// 没有 property 也没有属性约束项的为 `None`
    const PROPS: Option<PropsFn> = None;

    /// 经 [`Self::VERIFY`] 校验（`None` 为没有约束）
    fn ir_verify(&self, ctx: &Context, ssa: &SsaCfg<'_>, op: OpId) -> Result<(), VerifyMsg> {
        match Self::VERIFY {
            Some(f) => f(self, ctx, ssa, op),
            None => Ok(()),
        }
    }

    /// 经 [`Self::PROPS`] 做 property 转换检查（`None` 为不用查）
    fn ir_props(op: &Operation<'_>, itn: &Interners) -> Result<(), String>
    where
        Self: Sized,
    {
        match Self::PROPS {
            Some(f) => f(op, itn),
            None => Ok(()),
        }
    }
}

/// [`IRVerify::VERIFY`] 钩子
pub type VerifyFn<T> = fn(&T, &Context, &SsaCfg<'_>, OpId) -> Result<(), VerifyMsg>;
/// [`IRVerify::PROPS`] 钩子（不取结构体：在转成结构体之前就要查）
pub type PropsFn = fn(&Operation<'_>, &Interners) -> Result<(), String>;
