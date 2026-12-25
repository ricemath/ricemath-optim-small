--  Elementary functions and IEEE arithmetic are outside SPARK.

generic
   type Real is digits <>;
package Ricemath_Optim_Small.Generic_Floats with SPARK_Mode => Off is
   Zero            : constant Real := 0.0;
   One             : constant Real := 1.0;
   Two             : constant Real := 2.0;
   Half            : constant Real := 0.5;
   Epsilon         : constant Real := 2.0**(1 - Real'Machine_Mantissa);
   Max_Value       : constant Real := Real'Last;
   Min_Positive    : constant Real := Real'Model_Small;
   Mantissa_Digits : constant Positive := Real'Machine_Mantissa;
   function Infinity return Real;
   function NaN return Real;
   function From_F64 (V : Long_Float) return Real
   is (Real (V));
   function From_U32 (V : Count) return Real
   is (From_F64 (Long_Float (V)));
   function From_Len (N : Long_Long_Integer) return Real
   is (From_F64 (Long_Float (Long_Long_Integer'Min (N, 4_294_967_295))))
   with Pre => N >= 0;
   function To_F64 (V : Real) return Long_Float
   is (Long_Float (V));
   function Absolute (V : Real) return Real
   is (abs V);
   function Min (X, Y : Real) return Real
   is (if X < Y then X else Y);
   function Max (X, Y : Real) return Real
   is (if X > Y then X else Y);
   function Sqrt (V : Real) return Real;
   function Cbrt (V : Real) return Real;
   function Exp (V : Real) return Real;
   function Cos (V : Real) return Real;
   function Log (V : Real) return Real;
   --  Natural log, computed in Long_Float then rounded (as the Rust crate).
   function Expm1 (V : Real) return Real;
   --  exp (V) - 1 from the C library in Long_Float, rounded to Real.
   function Log1p (V : Real) return Real;
   --  ln (1 + V) from the C library in Long_Float, rounded to Real.
   function Atan (V : Real) return Real;
   --  Arc tangent, computed in Long_Float then rounded (as libm::atan).
   function Hypot (X, Y : Real) return Real;
   --  sqrt (X*X + Y*Y) in Long_Float without overflow, rounded to Real.
   function Is_Nan (V : Real) return Boolean
   is (V /= V);
   function Is_Finite (V : Real) return Boolean
   is (V >= -Real'Last and then V <= Real'Last);
end Ricemath_Optim_Small.Generic_Floats;
