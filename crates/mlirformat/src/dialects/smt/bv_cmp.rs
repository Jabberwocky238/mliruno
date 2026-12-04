#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `smt.bv.cmp`: compare bit-vectors interpreted as signed or unsigned
///
/// This operation compares bit-vector values, interpreting them as signed or
/// unsigned values depending on the predicate. The semantics are equivalent to
/// the `bvslt`, `bvsle`, `bvsgt`, `bvsge`, `bvult`, `bvule`, `bvugt`, or
/// `bvuge` operator defined in the SMT-LIB 2.7 standard depending on the
/// specified predicate. More precisely in the
/// [theory of FixedSizeBitVectors](https://smtlib.cs.uiowa.edu/Theories/FixedSizeBitVectors.smt2)
/// and the [QF_BV logic](https://smtlib.cs.uiowa.edu/Logics/QF_BV.smt2)
/// describing closed quantifier-free formulas over the theory of fixed-size
/// bit-vectors.
#[mlir::op(
    "smt.bv.cmp",
    format = "$pred $lhs `,` $rhs attr-dict `:` qualified(type($lhs))",
    results(result),
    types(
        "lhs" = Tp::Dialect("smt.bv"),
        "rhs" = Tp::Dialect("smt.bv"),
        "result" = Tp::Dialect("smt.bool")
    )
)]
pub struct BVCmpOp<'a> {
    #[slot(lhs_ty)]
    pub lhs: ValueId,
    #[slot(lhs_ty)]
    pub rhs: ValueId,
    #[attr(int = "i64")]
    pub pred: BVCmpPredicate,
    #[dtype(strip = "smt.bv")]
    pub lhs_ty: Type<'a>,
    #[dtype(is = "!smt.bool")]
    pub result: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept bv_cmp_upstream {
            input: r#"func.func @bitvectors() {
  %c5_bv32 = smt.bv.constant #smt.bv<5> : !smt.bv<32> {smt.some_attr}
  %c92_bv8 = smt.bv.constant #smt.bv<0x5c> : !smt.bv<8> {smt.some_attr}
  %c-1_bv8 = smt.bv.constant #smt.bv<-1> : !smt.bv<8>
  %c-1_bv1_neg = smt.bv.constant #smt.bv<-1> : !smt.bv<1>
  %c-1_bv1_pos = smt.bv.constant #smt.bv<1> : !smt.bv<1>

  %c = smt.bv.constant #smt.bv<0> : !smt.bv<32>

  %0 = smt.bv.neg %c {smt.some_attr} : !smt.bv<32>
  %1 = smt.bv.add %c, %c {smt.some_attr} : !smt.bv<32>
  %3 = smt.bv.mul %c, %c {smt.some_attr} : !smt.bv<32>
  %4 = smt.bv.urem %c, %c {smt.some_attr} : !smt.bv<32>
  %5 = smt.bv.srem %c, %c {smt.some_attr} : !smt.bv<32>
  %7 = smt.bv.smod %c, %c {smt.some_attr} : !smt.bv<32>
  %8 = smt.bv.shl %c, %c {smt.some_attr} : !smt.bv<32>
  %9 = smt.bv.lshr %c, %c {smt.some_attr} : !smt.bv<32>
  %10 = smt.bv.ashr %c, %c {smt.some_attr} : !smt.bv<32>
  %11 = smt.bv.udiv %c, %c {smt.some_attr} : !smt.bv<32>
  %12 = smt.bv.sdiv %c, %c {smt.some_attr} : !smt.bv<32>

  %13 = smt.bv.not %c {smt.some_attr} : !smt.bv<32>
  %14 = smt.bv.and %c, %c {smt.some_attr} : !smt.bv<32>
  %15 = smt.bv.or %c, %c {smt.some_attr} : !smt.bv<32>
  %16 = smt.bv.xor %c, %c {smt.some_attr} : !smt.bv<32>

  %17 = smt.bv.cmp slt %c, %c {smt.some_attr} : !smt.bv<32>
  %18 = smt.bv.cmp sle %c, %c {smt.some_attr} : !smt.bv<32>
  %19 = smt.bv.cmp sgt %c, %c {smt.some_attr} : !smt.bv<32>
  %20 = smt.bv.cmp sge %c, %c {smt.some_attr} : !smt.bv<32>
  %21 = smt.bv.cmp ult %c, %c {smt.some_attr} : !smt.bv<32>
  %22 = smt.bv.cmp ule %c, %c {smt.some_attr} : !smt.bv<32>
  %23 = smt.bv.cmp ugt %c, %c {smt.some_attr} : !smt.bv<32>
  %24 = smt.bv.cmp uge %c, %c {smt.some_attr} : !smt.bv<32>

  %25 = smt.bv.concat %c, %c {smt.some_attr} : !smt.bv<32>, !smt.bv<32>
  %26 = smt.bv.extract %c from 8 {smt.some_attr} : (!smt.bv<32>) -> !smt.bv<16>
  %27 = smt.bv.repeat 2 times %c {smt.some_attr} : !smt.bv<32>

  %29 = smt.bv2int %c {smt.some_attr} : !smt.bv<32>
  %28 = smt.bv2int %c signed {smt.some_attr} : !smt.bv<32>

  return
}
"#,
            custom: r#"module {
  func.func @bitvectors() {
    %c5_bv32 = smt.bv.constant #smt.bv<5> : !smt.bv<32> {smt.some_attr}
    %c92_bv8 = smt.bv.constant #smt.bv<92> : !smt.bv<8> {smt.some_attr}
    %c-1_bv8 = smt.bv.constant #smt.bv<-1> : !smt.bv<8>
    %c-1_bv1 = smt.bv.constant #smt.bv<-1> : !smt.bv<1>
    %c-1_bv1_0 = smt.bv.constant #smt.bv<-1> : !smt.bv<1>
    %c0_bv32 = smt.bv.constant #smt.bv<0> : !smt.bv<32>
    %0 = smt.bv.neg %c0_bv32 {smt.some_attr} : !smt.bv<32>
    %1 = smt.bv.add %c0_bv32, %c0_bv32 {smt.some_attr} : !smt.bv<32>
    %2 = smt.bv.mul %c0_bv32, %c0_bv32 {smt.some_attr} : !smt.bv<32>
    %3 = smt.bv.urem %c0_bv32, %c0_bv32 {smt.some_attr} : !smt.bv<32>
    %4 = smt.bv.srem %c0_bv32, %c0_bv32 {smt.some_attr} : !smt.bv<32>
    %5 = smt.bv.smod %c0_bv32, %c0_bv32 {smt.some_attr} : !smt.bv<32>
    %6 = smt.bv.shl %c0_bv32, %c0_bv32 {smt.some_attr} : !smt.bv<32>
    %7 = smt.bv.lshr %c0_bv32, %c0_bv32 {smt.some_attr} : !smt.bv<32>
    %8 = smt.bv.ashr %c0_bv32, %c0_bv32 {smt.some_attr} : !smt.bv<32>
    %9 = smt.bv.udiv %c0_bv32, %c0_bv32 {smt.some_attr} : !smt.bv<32>
    %10 = smt.bv.sdiv %c0_bv32, %c0_bv32 {smt.some_attr} : !smt.bv<32>
    %11 = smt.bv.not %c0_bv32 {smt.some_attr} : !smt.bv<32>
    %12 = smt.bv.and %c0_bv32, %c0_bv32 {smt.some_attr} : !smt.bv<32>
    %13 = smt.bv.or %c0_bv32, %c0_bv32 {smt.some_attr} : !smt.bv<32>
    %14 = smt.bv.xor %c0_bv32, %c0_bv32 {smt.some_attr} : !smt.bv<32>
    %15 = smt.bv.cmp slt %c0_bv32, %c0_bv32 {smt.some_attr} : !smt.bv<32>
    %16 = smt.bv.cmp sle %c0_bv32, %c0_bv32 {smt.some_attr} : !smt.bv<32>
    %17 = smt.bv.cmp sgt %c0_bv32, %c0_bv32 {smt.some_attr} : !smt.bv<32>
    %18 = smt.bv.cmp sge %c0_bv32, %c0_bv32 {smt.some_attr} : !smt.bv<32>
    %19 = smt.bv.cmp ult %c0_bv32, %c0_bv32 {smt.some_attr} : !smt.bv<32>
    %20 = smt.bv.cmp ule %c0_bv32, %c0_bv32 {smt.some_attr} : !smt.bv<32>
    %21 = smt.bv.cmp ugt %c0_bv32, %c0_bv32 {smt.some_attr} : !smt.bv<32>
    %22 = smt.bv.cmp uge %c0_bv32, %c0_bv32 {smt.some_attr} : !smt.bv<32>
    %23 = smt.bv.concat %c0_bv32, %c0_bv32 {smt.some_attr} : !smt.bv<32>, !smt.bv<32>
    %24 = smt.bv.extract %c0_bv32 from 8 {smt.some_attr} : (!smt.bv<32>) -> !smt.bv<16>
    %25 = smt.bv.repeat 2 times %c0_bv32 {smt.some_attr} : !smt.bv<32>
    %26 = smt.bv2int %c0_bv32 {smt.some_attr} : !smt.bv<32>
    %27 = smt.bv2int %c0_bv32 signed {smt.some_attr} : !smt.bv<32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "bitvectors"}> ({
    %0 = "smt.bv.constant"() <{value = #smt.bv<5> : !smt.bv<32>}> {smt.some_attr} : () -> !smt.bv<32>
    %1 = "smt.bv.constant"() <{value = #smt.bv<92> : !smt.bv<8>}> {smt.some_attr} : () -> !smt.bv<8>
    %2 = "smt.bv.constant"() <{value = #smt.bv<-1> : !smt.bv<8>}> : () -> !smt.bv<8>
    %3 = "smt.bv.constant"() <{value = #smt.bv<-1> : !smt.bv<1>}> : () -> !smt.bv<1>
    %4 = "smt.bv.constant"() <{value = #smt.bv<-1> : !smt.bv<1>}> : () -> !smt.bv<1>
    %5 = "smt.bv.constant"() <{value = #smt.bv<0> : !smt.bv<32>}> : () -> !smt.bv<32>
    %6 = "smt.bv.neg"(%5) {smt.some_attr} : (!smt.bv<32>) -> !smt.bv<32>
    %7 = "smt.bv.add"(%5, %5) {smt.some_attr} : (!smt.bv<32>, !smt.bv<32>) -> !smt.bv<32>
    %8 = "smt.bv.mul"(%5, %5) {smt.some_attr} : (!smt.bv<32>, !smt.bv<32>) -> !smt.bv<32>
    %9 = "smt.bv.urem"(%5, %5) {smt.some_attr} : (!smt.bv<32>, !smt.bv<32>) -> !smt.bv<32>
    %10 = "smt.bv.srem"(%5, %5) {smt.some_attr} : (!smt.bv<32>, !smt.bv<32>) -> !smt.bv<32>
    %11 = "smt.bv.smod"(%5, %5) {smt.some_attr} : (!smt.bv<32>, !smt.bv<32>) -> !smt.bv<32>
    %12 = "smt.bv.shl"(%5, %5) {smt.some_attr} : (!smt.bv<32>, !smt.bv<32>) -> !smt.bv<32>
    %13 = "smt.bv.lshr"(%5, %5) {smt.some_attr} : (!smt.bv<32>, !smt.bv<32>) -> !smt.bv<32>
    %14 = "smt.bv.ashr"(%5, %5) {smt.some_attr} : (!smt.bv<32>, !smt.bv<32>) -> !smt.bv<32>
    %15 = "smt.bv.udiv"(%5, %5) {smt.some_attr} : (!smt.bv<32>, !smt.bv<32>) -> !smt.bv<32>
    %16 = "smt.bv.sdiv"(%5, %5) {smt.some_attr} : (!smt.bv<32>, !smt.bv<32>) -> !smt.bv<32>
    %17 = "smt.bv.not"(%5) {smt.some_attr} : (!smt.bv<32>) -> !smt.bv<32>
    %18 = "smt.bv.and"(%5, %5) {smt.some_attr} : (!smt.bv<32>, !smt.bv<32>) -> !smt.bv<32>
    %19 = "smt.bv.or"(%5, %5) {smt.some_attr} : (!smt.bv<32>, !smt.bv<32>) -> !smt.bv<32>
    %20 = "smt.bv.xor"(%5, %5) {smt.some_attr} : (!smt.bv<32>, !smt.bv<32>) -> !smt.bv<32>
    %21 = "smt.bv.cmp"(%5, %5) <{pred = 0 : i64}> {smt.some_attr} : (!smt.bv<32>, !smt.bv<32>) -> !smt.bool
    %22 = "smt.bv.cmp"(%5, %5) <{pred = 1 : i64}> {smt.some_attr} : (!smt.bv<32>, !smt.bv<32>) -> !smt.bool
    %23 = "smt.bv.cmp"(%5, %5) <{pred = 2 : i64}> {smt.some_attr} : (!smt.bv<32>, !smt.bv<32>) -> !smt.bool
    %24 = "smt.bv.cmp"(%5, %5) <{pred = 3 : i64}> {smt.some_attr} : (!smt.bv<32>, !smt.bv<32>) -> !smt.bool
    %25 = "smt.bv.cmp"(%5, %5) <{pred = 4 : i64}> {smt.some_attr} : (!smt.bv<32>, !smt.bv<32>) -> !smt.bool
    %26 = "smt.bv.cmp"(%5, %5) <{pred = 5 : i64}> {smt.some_attr} : (!smt.bv<32>, !smt.bv<32>) -> !smt.bool
    %27 = "smt.bv.cmp"(%5, %5) <{pred = 6 : i64}> {smt.some_attr} : (!smt.bv<32>, !smt.bv<32>) -> !smt.bool
    %28 = "smt.bv.cmp"(%5, %5) <{pred = 7 : i64}> {smt.some_attr} : (!smt.bv<32>, !smt.bv<32>) -> !smt.bool
    %29 = "smt.bv.concat"(%5, %5) {smt.some_attr} : (!smt.bv<32>, !smt.bv<32>) -> !smt.bv<64>
    %30 = "smt.bv.extract"(%5) <{lowBit = 8 : i32}> {smt.some_attr} : (!smt.bv<32>) -> !smt.bv<16>
    %31 = "smt.bv.repeat"(%5) {smt.some_attr} : (!smt.bv<32>) -> !smt.bv<64>
    %32 = "smt.bv2int"(%5) {smt.some_attr} : (!smt.bv<32>) -> !smt.int
    %33 = "smt.bv2int"(%5) <{is_signed}> {smt.some_attr} : (!smt.bv<32>) -> !smt.int
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
