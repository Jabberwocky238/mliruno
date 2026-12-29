//! 机器方言（aarch64、riscv …）的字段 trait，以及 op 宏 `asmfmt` / `mcfmt` 生成代码用到的方法（SPEC 6.8.1）。
//!
//! - [`Reg`]：寄存器类型。寄存器放在值的类型上（SPEC 6.7），op 结构体里的寄存器结果字段就是它，就地与 `Type` 互转。
//! - [`AsmValue`]：汇编里的一个非寄存器操作数（立即数、符号、条件码 …）。
//! - [`McBits`]：机器码里的一个非寄存器字段（整数，或要登记 fixup 的符号）。
//! - 读写零件挂在 [`AsmCursor`]、[`AsmPrinter`]、[`McCursor`]、[`McOut`] 上。

use alloc::format;
use alloc::string::String;

use mlircontext::{Attribute, Signedness, Type, ValueId};

use crate::{AsmCursor, AsmPrinter, Cursor, McCursor, McOut, ParseError, PrintError, PropValue, SsaCfg, Target};
use mlircontext::Slot;

/// 寄存器类型：`!aarch64.x<5>`、`!riscv.x<10>` 这类值类型在 Rust 里的样子。
pub trait Reg: Sized + Copy + Default {
    /// 寄存器类型的驻留句柄（当场驻留，[`Op::state`](mlircontext::Op::state) 用）
    fn ty(self, itn: &mlircontext::Interners) -> mlircontext::Ty {
        itn.legacy_ty(&self.to_type())
    }

    /// 从值的类型读；不是本类寄存器为 `Err`
    fn from_type(t: &Type<'_>) -> Result<Self, ()>;

    fn to_type(self) -> Type<'static>;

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
    fn of_value(ssa: &SsaCfg<'_>, v: ValueId, op: &str) -> Result<Self, PrintError> {
        Self::from_type(ssa.value(v).ty()).map_err(|()| PrintError::new(format!("{op}: 操作数类型 {} 不是该类寄存器", ssa.value(v).ty())))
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

/// 汇编里的一个非寄存器操作数。
pub trait AsmValue: Sized {
    fn asm_print(&self) -> Result<String, PrintError>;

    fn asm_parse(p: &mut AsmCursor<'_>) -> Result<Self, ParseError>;
}

/// 机器码里的一个非寄存器字段。
pub trait McBits: Sized {
    /// 解码时从最高覆盖位符号扩展；编码时按有符号检查范围
    const SIGNED: bool;

    /// 要编进去的数；`None`：是符号，位填 0、经 [`McBits::target`] 登记 fixup
    fn to_bits(&self) -> Option<i64>;

    /// 解码出的数还原成字段；不合法的值（保留编码）为 `None`
    fn from_bits(v: i64) -> Option<Self>;

    /// 符号目标与加数（[`McBits::to_bits`] 为 `None` 时）
    fn target(&self) -> Option<(Target, i64)> {
        None
    }

    /// 同 [`McBits::SIGNED`]（给只有值、写不出类型的地方用）
    fn signed(&self) -> bool {
        Self::SIGNED
    }

    /// 解码：覆盖到位 `hi` 的原始位 `raw` 还原成字段
    fn from_raw(raw: u64, hi: u32) -> Option<Self> {
        Self::from_bits(if Self::SIGNED { sext(raw, hi) } else { raw as i64 })
    }
}

/// `raw` 在位 `hi` 处符号扩展
fn sext(raw: u64, hi: u32) -> i64 {
    let shift = 63 - hi;
    ((raw << shift) as i64) >> shift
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
            fn from_attr(_: &mlircontext::Interners, a: Option<&Attribute<'_>>, _: &Slot) -> Result<Self, ()> {
                match a {
                    None => Ok(0),
                    Some(a @ Attribute::Int { .. }) => {
                        // 按自带类型（不带类型时按 i64）读，再按本类型的符号取值
                        let i = a.int_own().or_else(|| a.int_at(&Type::Integer { signedness: Signedness::Signless, width: 64 })).ok_or(())?;
                        <$t>::try_from(if $signed { i.signed() } else { i.unsigned() as i128 }).map_err(|_| ())
                    }
                    Some(_) => Err(()),
                }
            }

            fn to_attr(&self, _: &mlircontext::Interners, spec: &Slot) -> Option<Attribute<'static>> {
                // 带上类型（缺省 i64，同读入不带类型的数）：打印后再读回来是同一个属性
                let ty = spec.int.and_then(mlircontext::Slot::int_type_of).or(Some(Type::Integer { signedness: Signedness::Signless, width: 64 }));
                Some(Attribute::of_int(*self as i128, ty.unwrap_or(Type::Integer { signedness: Signedness::Signless, width: 64 })))
            }

            fn parse(p: &mut Cursor<'_, '_>, _: &Slot) -> Result<Self, ParseError> {
                let neg = p.eat("-");
                let v: i128 = p.number()?;
                let v = if neg { -v } else { v };
                <$t>::try_from(v).or_else(|_| p.err(format!("{v} 超出 {} 的范围", stringify!($t))))
            }

            fn print(&self, _: &mlircontext::Interners, _: &Slot) -> String {
                format!("{self}")
            }

            fn present(&self, _: &mlircontext::Interners, _: &Slot) -> bool {
                *self != 0
            }

            fn absent(_: &mlircontext::Interners, _: &Slot) -> Self {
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

impl McBits for bool {
    const SIGNED: bool = false;

    fn to_bits(&self) -> Option<i64> {
        Some(i64::from(*self))
    }

    fn from_bits(v: i64) -> Option<Self> {
        Some(v != 0)
    }
}

/// `N` 位无符号立即数（汇编、IR 读入时检查范围）
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct UImm<const N: u32>(pub u32);

impl<const N: u32> UImm<N> {
    /// `v` 放得进 `N` 位
    fn fits(v: i128) -> bool {
        (0..1i128 << N).contains(&v)
    }
}

impl<const N: u32> AsmValue for UImm<N> {
    fn asm_print(&self) -> Result<String, PrintError> {
        Ok(format!("{}", self.0))
    }

    fn asm_parse(p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        let v = p.int()?;
        if Self::fits(v) { Ok(Self(v as u32)) } else { p.err(format!("{v} 超出 {N} 位无符号数的范围")) }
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

impl<const N: u32> PropValue for UImm<N> {
    fn from_attr(itn: &mlircontext::Interners, a: Option<&Attribute<'_>>, spec: &Slot) -> Result<Self, ()> {
        let v = <u32 as PropValue>::from_attr(itn, a, spec)?;
        if Self::fits(i128::from(v)) { Ok(Self(v)) } else { Err(()) }
    }

    fn to_attr(&self, itn: &mlircontext::Interners, spec: &Slot) -> Option<Attribute<'static>> {
        self.0.to_attr(itn, spec)
    }

    fn parse(p: &mut Cursor<'_, '_>, spec: &Slot) -> Result<Self, ParseError> {
        let v = <u32 as PropValue>::parse(p, spec)?;
        if Self::fits(i128::from(v)) { Ok(Self(v)) } else { p.err(format!("{v} 超出 {N} 位无符号数的范围")) }
    }

    fn print(&self, itn: &mlircontext::Interners, spec: &Slot) -> String {
        self.0.print(itn, spec)
    }

    fn present(&self, itn: &mlircontext::Interners, spec: &Slot) -> bool {
        self.0.present(itn, spec)
    }

    fn absent(_: &mlircontext::Interners, _: &Slot) -> Self {
        Self(0)
    }

    fn ahead(p: &mut Cursor<'_, '_>, spec: &Slot) -> bool {
        <u32 as PropValue>::ahead(p, spec)
    }
}

/// 右移的移位量 `1..=L`（`L` 为道宽）：编码成 `L - n`（NEON 移位立即数 `immh:immb = 2L - n` 的低位，高位是道宽的前缀，在 op 上）
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RShift<const L: u32>(pub u32);

impl<const L: u32> RShift<L> {
    fn fits(v: i128) -> bool {
        (1..=i128::from(L)).contains(&v)
    }
}

impl<const L: u32> AsmValue for RShift<L> {
    fn asm_print(&self) -> Result<String, PrintError> {
        Ok(format!("{}", self.0))
    }

    fn asm_parse(p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        let v = p.int()?;
        if Self::fits(v) { Ok(Self(v as u32)) } else { p.err(format!("{v} 不在 1..={L} 里")) }
    }
}

impl<const L: u32> McBits for RShift<L> {
    const SIGNED: bool = false;

    fn to_bits(&self) -> Option<i64> {
        Self::fits(i128::from(self.0)).then(|| i64::from(L - self.0))
    }

    fn from_bits(v: i64) -> Option<Self> {
        let n = i64::from(L) - v;
        Self::fits(i128::from(n)).then(|| Self(n as u32))
    }
}

impl<const L: u32> PropValue for RShift<L> {
    fn from_attr(itn: &mlircontext::Interners, a: Option<&Attribute<'_>>, spec: &Slot) -> Result<Self, ()> {
        let v = <u32 as PropValue>::from_attr(itn, a, spec)?;
        if Self::fits(i128::from(v)) { Ok(Self(v)) } else { Err(()) }
    }

    fn to_attr(&self, itn: &mlircontext::Interners, spec: &Slot) -> Option<Attribute<'static>> {
        self.0.to_attr(itn, spec)
    }

    fn parse(p: &mut Cursor<'_, '_>, spec: &Slot) -> Result<Self, ParseError> {
        let v = <u32 as PropValue>::parse(p, spec)?;
        if Self::fits(i128::from(v)) { Ok(Self(v)) } else { p.err(format!("{v} 不在 1..={L} 里")) }
    }

    fn print(&self, itn: &mlircontext::Interners, spec: &Slot) -> String {
        self.0.print(itn, spec)
    }

    fn present(&self, itn: &mlircontext::Interners, spec: &Slot) -> bool {
        self.0.present(itn, spec)
    }

    fn absent(_: &mlircontext::Interners, _: &Slot) -> Self {
        Self(1)
    }

    fn ahead(p: &mut Cursor<'_, '_>, spec: &Slot) -> bool {
        <u32 as PropValue>::ahead(p, spec)
    }
}

/// 成对存取的字节偏移：编码成按 `S` 字节缩放的 7 位有符号数（`ldp q, q, [x, #imm]` 的 `imm7 × 16`），即 `S` 的倍数、
/// `-64 * S..=63 * S`
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PairOff<const S: i64>(pub i64);

impl<const S: i64> PairOff<S> {
    /// 放得进编码
    pub fn fits(v: i64) -> bool {
        v % S == 0 && (-64..=63).contains(&(v / S))
    }
}

impl<const S: i64> AsmValue for PairOff<S> {
    fn asm_print(&self) -> Result<String, PrintError> {
        Ok(format!("{}", self.0))
    }

    fn asm_parse(p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        let v = p.int()?;
        match i64::try_from(v) {
            Ok(v) if Self::fits(v) => Ok(Self(v)),
            _ => p.err(format!("{v} 不是 {S} 的倍数或不在 {}..={} 里", -64 * S, 63 * S)),
        }
    }
}

impl<const S: i64> McBits for PairOff<S> {
    const SIGNED: bool = true;

    fn to_bits(&self) -> Option<i64> {
        Self::fits(self.0).then(|| self.0 / S)
    }

    fn from_bits(v: i64) -> Option<Self> {
        let off = v * S;
        Self::fits(off).then_some(Self(off))
    }
}

impl<const S: i64> PropValue for PairOff<S> {
    fn from_attr(itn: &mlircontext::Interners, a: Option<&Attribute<'_>>, spec: &Slot) -> Result<Self, ()> {
        let v = <i64 as PropValue>::from_attr(itn, a, spec)?;
        if Self::fits(v) { Ok(Self(v)) } else { Err(()) }
    }

    fn to_attr(&self, itn: &mlircontext::Interners, spec: &Slot) -> Option<Attribute<'static>> {
        self.0.to_attr(itn, spec)
    }

    fn parse(p: &mut Cursor<'_, '_>, spec: &Slot) -> Result<Self, ParseError> {
        let v = <i64 as PropValue>::parse(p, spec)?;
        if Self::fits(v) { Ok(Self(v)) } else { p.err(format!("{v} 不是 {S} 的倍数或不在 {}..={} 里", -64 * S, 63 * S)) }
    }

    fn print(&self, itn: &mlircontext::Interners, spec: &Slot) -> String {
        self.0.print(itn, spec)
    }

    fn present(&self, itn: &mlircontext::Interners, spec: &Slot) -> bool {
        self.0.present(itn, spec)
    }

    fn absent(_: &mlircontext::Interners, _: &Slot) -> Self {
        Self(0)
    }

    fn ahead(p: &mut Cursor<'_, '_>, spec: &Slot) -> bool {
        <i64 as PropValue>::ahead(p, spec)
    }
}

impl AsmCursor<'_> {
    /// 读一个整数（十进制或 `0x`，可带 `-`），不含前面的 `#`
    pub fn int(&mut self) -> Result<i128, ParseError> {
        // 同 llvm-mc，可带正号：`+4`
        let neg = self.eat("-");
        if !neg {
            self.eat("+");
        }
        let w = self.word()?;
        let v = match w.strip_prefix("0x").or_else(|| w.strip_prefix("0X")) {
            Some(h) => i128::from_str_radix(h, 16),
            None => w.parse::<i128>(),
        };
        let v = v.or_else(|_| self.err(format!("`{w}` 不是整数")))?;
        Ok(if neg { -v } else { v })
    }

    /// 读一个寄存器名
    pub fn reg<R: Reg>(&mut self) -> Result<R, ParseError> {
        // 寄存器列表 `{v1.16b, v2.16b}`（元组）整段交给寄存器类型认
        let w = match self.braced() {
            Some(w) => w,
            None => self.word()?,
        };
        R::from_asm(w).map_or_else(|| self.err(format!("寄存器 `{w}` 无效")), Ok)
    }

    /// 读一个完整的字面量：标识符类的要整词相同，标点按前缀；读不到时位置不动
    pub fn lit(&mut self, lit: &str) -> bool {
        if !lit.starts_with(|c: char| c.is_ascii_alphabetic()) {
            return self.eat(lit);
        }
        let at = self.pos();
        if self.word().is_ok_and(|w| w == lit) {
            return true;
        }
        self.reset(at);
        false
    }

    /// 同 [`AsmCursor::lit`]，读不到时报错
    pub fn expect_lit(&mut self, lit: &str) -> Result<(), ParseError> {
        if self.lit(lit) { Ok(()) } else { self.err(format!("应为 `{lit}`")) }
    }
}

impl AsmPrinter {
    /// 往一行汇编里接一个词：`[`、`#`、`(`、`{` 之后与 `,`、`]`、`)`、`}`、`!` 之前不加空格，其余用一个空格隔开
    pub fn push(&self, out: &mut String, tok: &str) {
        // 车道下标 `[k]` 紧贴前面的向量寄存器（`v0.h[3]`、`v2.s[1]`）：前一个词带排列（含 `.`）
        let lane = tok.starts_with('[') && out.rsplit(' ').next().is_some_and(|w| w.contains('.') && !w.ends_with(','));
        // riscv 的 `4(sp)`：`(` 紧贴偏移；逗号后面照旧空一格
        let base = tok.starts_with('(') && !out.ends_with(',');
        let glue = out.is_empty() || lane || base || out.ends_with(['[', '#', '(', '{']) || tok.starts_with([',', ']', ')', '}', '!']);
        if !glue {
            out.push(' ');
        }
        out.push_str(tok);
    }
}

impl McCursor<'_> {
    /// 开头 `n` 字节（2 或 4）按小端读成的字；不足为 `None`
    pub fn word_le(&self, n: usize) -> Option<u64> {
        let b = self.peek_bytes();
        (b.len() >= n).then(|| b[..n].iter().rev().fold(0u64, |w, &x| w << 8 | u64::from(x)))
    }

    /// 解码出的编号 `n` 装进寄存器 `r`
    pub fn reg<R: Reg>(&self, r: R, n: u64) -> Result<R, ParseError> {
        u32::try_from(n).ok().and_then(|n| r.with_num(n)).map_or_else(|| self.err(format!("寄存器编号 {n} 无效")), Ok)
    }

    /// 跳转目标：原始位 `raw` 在位 `hi` 处符号扩展得到相对本条指令的字节位移
    pub fn target_raw(&mut self, ssa: &mut SsaCfg<'_>, raw: u64, hi: u32) -> Result<mlircontext::BlockId, ParseError> {
        self.target(ssa, sext(raw, hi))
    }
}

impl McOut<'_> {
    /// 字段 `field` 的值 `v` 编进覆盖位 `lo..=hi`：低于 `lo` 的位须为 0，按有无符号检查范围；返回补码（只取 `lo..=hi` 用）
    pub fn field(&self, v: i64, lo: u32, hi: u32, signed: bool, op: &str, field: &str) -> Result<u64, PrintError> {
        let ok = if signed {
            let lim = 1i128 << hi;
            (-lim..lim).contains(&i128::from(v))
        } else {
            v >= 0 && (v as u128) < 1u128 << (hi + 1)
        };
        if !ok || v & ((1i64 << lo) - 1) != 0 {
            return Err(PrintError::new(format!("{op}: `{field}` = {v} 放不进位 [{hi}:{lo}]")));
        }
        Ok(v as u64)
    }
}
