--  IEEE special values need representation conversion.

generic
   type Real is digits <>;
function Ricemath_Optim_Special (Quiet : Boolean) return Real
with SPARK_Mode => Off;
