//! IR 文字模式的读写接口。
//!
//! 函数类 op（`func.func`、`gpu.func` 等）共用的签名读写，对应 MLIR 的 `function_interface_impl`。
//!
//! 参数：带函数体时写 `%arg0: t {attrs}`，声明时只写 `t {attrs}`；结果：单个且无属性时写 `-> t`，否则 `-> (t {attrs}, ..)`。
//! 每个参数 / 结果的属性存成 `[{..}, {}, ..]`（全为空时不存）。

use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Attr, AttrData, BlockId, Context, OpId, Operation, StaticSingleAssignment, Sym, Ty, TypeData, ValueId};

use crate::{Cursor, ParseError, Printer, VerifyMsg};

/// IR 文字模式的解析：从游标读出本结构体（op 读的是名字之后的 custom 形式）。
///
/// 读到的值、region、块参数通过 `ssa` 建立；名字作用域与文本位置在游标里。没有 custom 形式的 op 用缺省实现（一律报错）。
pub trait IRParse<'a> {
    fn ir_parse(ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError>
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

    /// region 里 op 的默认方言（MLIR 的 `getDefaultDialect`）：里面的 op 可以省略这一前缀
    const DEFAULT_DIALECT: &str = "";

    /// 没有 custom 形式的（[`Self::PRINT`] 为 `None`）用缺省实现
    fn ir_print(&self, ctx: &Context, ssa: &StaticSingleAssignment<'_>, p: &Printer<'_>) -> String {
        let _ = (ctx, ssa, p);
        String::new()
    }
}

/// [`IRPrint::PRINT`] 钩子
pub type PrintFn<T> = fn(&T, &Context, &StaticSingleAssignment<'_>, &Printer<'_>) -> String;
/// [`IRPrint::RESULT_NAMES`] 钩子
pub type ResultNamesFn<T> = fn(&T, &StaticSingleAssignment<'_>) -> Vec<Option<String>>;
/// [`IRPrint::ARG_NAMES`] 钩子（第二个参数是 region 编号）
pub type ArgNamesFn<T> = fn(&T, &StaticSingleAssignment<'_>, usize) -> Vec<Option<String>>;
/// [`IRPrint::SHADOW_ARGS`] 钩子（第二个参数是 region 编号）
pub type ShadowArgsFn<T> = fn(&T, &StaticSingleAssignment<'_>, usize) -> Vec<ValueId>;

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
    fn ir_verify(&self, ctx: &Context, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Result<(), VerifyMsg> {
        match Self::VERIFY {
            Some(f) => f(self, ctx, ssa, op),
            None => Ok(()),
        }
    }

    /// 经 [`Self::PROPS`] 做 property 转换检查（`None` 为不用查）
    fn ir_props(op: &Operation, ctx: &Context) -> Result<(), String>
    where
        Self: Sized,
    {
        match Self::PROPS {
            Some(f) => f(op, ctx),
            None => Ok(()),
        }
    }
}

/// [`IRVerify::VERIFY`] 钩子
pub type VerifyFn<T> = fn(&T, &Context, &StaticSingleAssignment<'_>, OpId) -> Result<(), VerifyMsg>;
/// [`IRVerify::PROPS`] 钩子（不取结构体：在转成结构体之前就要查）
pub type PropsFn = fn(&Operation, &Context) -> Result<(), String>;

// ---- 函数类 op 的签名 ----

/// 在 region 之前写出的一个入口块参数：名字、类型、位置
pub(crate) type EntryArg = (Sym, Ty, Option<Sym>);

/// 读到的参数：带名字的（region 之前写出的入口块参数）、各参数类型、各参数的属性
pub(crate) struct Args {
    pub named: Vec<EntryArg>,
    pub types: Vec<Ty>,
    pub attrs: Vec<Vec<(Sym, Attr)>>,
}

impl Args {
    /// `(%arg0: t {attrs}, ..)` 或 `(t {attrs}, ..)`
    pub(crate) fn parse(p: &mut Cursor<'_, '_>) -> Result<Args, ParseError> {
        Args::parse_variadic(p, false).map(|(a, _)| a)
    }

    /// 同 [`Args::parse`]，`allow_variadic` 时末尾可以写 `...`（`llvm.func`）：返回参数与是否变参
    pub(crate) fn parse_variadic(p: &mut Cursor<'_, '_>, allow_variadic: bool) -> Result<(Args, bool), ParseError> {
        let mut a = Args { named: Vec::new(), types: Vec::new(), attrs: Vec::new() };
        let mut variadic = false;
        p.expect("(")?;
        if p.eat(")") {
            return Ok((a, variadic));
        }
        loop {
            p.ws();
            if allow_variadic && p.eat("...") {
                variadic = true;
                break;
            }
            if p.peek() == Some(b'%') {
                let name = p.value_name()?;
                p.expect(":")?;
                let ty = p.ty()?;
                let attrs = p.opt_dict()?;
                let loc = p.opt_loc()?;
                a.types.push(ty);
                a.named.push((name, ty, loc));
                a.attrs.push(attrs);
            } else {
                a.types.push(p.ty()?);
                a.attrs.push(p.opt_dict()?);
            }
            if !p.eat(",") {
                break;
            }
        }
        p.expect(")")?;
        Ok((a, variadic))
    }

    /// `-> t` / `-> (t {attrs}, ..)`；没有 `->` 时没有结果
    pub(crate) fn parse_results(p: &mut Cursor<'_, '_>) -> Result<(Vec<Ty>, Vec<Vec<(Sym, Attr)>>), ParseError> {
        let (mut types, mut attrs) = (Vec::new(), Vec::new());
        if !p.eat("->") {
            return Ok((types, attrs));
        }
        if p.eat("(") {
            if !p.eat(")") {
                loop {
                    types.push(p.ty()?);
                    attrs.push(p.opt_dict()?);
                    if !p.eat(",") {
                        break;
                    }
                }
                p.expect(")")?;
            }
        } else {
            types.push(p.ty()?);
            attrs.push(Vec::new());
        }
        Ok((types, attrs))
    }

    /// 每个参数 / 结果的属性字典：全为空时为 `None`，否则 `[{..}, {}, ..]`
    pub(crate) fn per_value(ctx: &Context, dicts: Vec<Vec<(Sym, Attr)>>) -> Option<Attr> {
        if dicts.iter().all(Vec::is_empty) {
            return None;
        }
        Some(ctx.attr(AttrData::Array(dicts.into_iter().map(|d| ctx.attr(AttrData::Dict(d.into()))).collect())))
    }

    /// [`Args::per_value`] 的第 `i` 个字典（没有为空）
    pub(crate) fn dict_at<'t>(ctx: &'t Context, a: &Option<Attr>, i: usize) -> &'t [(Sym, Attr)] {
        match a.map(|a| ctx.attr_data(a)) {
            Some(AttrData::Array(xs)) => match xs.get(i).map(|&x| ctx.attr_data(x)) {
                Some(AttrData::Dict(d)) => d,
                _ => &[],
            },
            _ => &[],
        }
    }

    /// ` {a = 1}`，空字典为空串
    pub(crate) fn dict_text(ctx: &Context, d: &[(Sym, Attr)]) -> String {
        if d.is_empty() {
            return String::new();
        }
        let parts: Vec<String> = d.iter().map(|&(n, a)| Printer::named(ctx, n, a)).collect();
        format!(" {{{}}}", parts.join(", "))
    }

    /// `(%arg0: t {attrs}, ..)`（有入口块时）或 `(t {attrs}, ..)`
    pub(crate) fn print(p: &Printer<'_>, ssa: &StaticSingleAssignment<'_>, entry: Option<BlockId>, inputs: &[Ty], arg_attrs: &Option<Attr>) -> String {
        let ctx = ssa.ctx();
        let args: Vec<String> = inputs
            .iter()
            .enumerate()
            .map(|(i, &t)| {
                let t = Printer::ty(ctx, t);
                let d = Args::dict_text(ctx, Args::dict_at(ctx, arg_attrs, i));
                match entry.and_then(|b| ssa.block(b).args().get(i).copied()) {
                    // 带函数体时参数属性按 region 参数打印：mlir-opt 不统计其中的别名
                    Some(v) => format!("{}: {t}{}{}", p.value(v), p.unvisited(&d), p.arg_loc(ssa, v)),
                    None => format!("{t}{d}"),
                }
            })
            .collect();
        format!("({})", args.join(", "))
    }

    /// ` -> t` / ` -> (t {attrs}, ..)`；没有结果为空串
    pub(crate) fn print_results(ctx: &Context, results: &[Ty], res_attrs: &Option<Attr>) -> String {
        let any_attrs = (0..results.len()).any(|i| !Args::dict_at(ctx, res_attrs, i).is_empty());
        match results {
            [] => String::new(),
            [t] if !any_attrs && !matches!(ctx.ty_data(*t), TypeData::Function { .. }) => format!(" -> {}", Printer::ty(ctx, *t)),
            ts => {
                let parts: Vec<String> = ts.iter().enumerate().map(|(i, t)| format!("{}{}", Printer::ty(ctx, *t), Args::dict_text(ctx, Args::dict_at(ctx, res_attrs, i)))).collect();
                format!(" -> ({})", parts.join(", "))
            }
        }
    }
}
