with Ada.Numerics.Generic_Elementary_Functions;

package body Ricemath_Optim_Small.Generic_Floats is
   package Math is new Ada.Numerics.Generic_Elementary_Functions (Real);
   package Math64 is new
     Ada.Numerics.Generic_Elementary_Functions (Long_Float);
   function Infinity return Real is
      V : Real := Real'Last;
      pragma Volatile (V);
   begin
      V := V * V;
      return V;
   end Infinity;
   function NaN return Real
   is (Infinity - Infinity);
   function Sqrt (V : Real) return Real
   is (if Is_Nan (V) or else V < 0.0
       then NaN
       elsif not Is_Finite (V) or else V = 0.0
       then V
       else Math.Sqrt (V));
   function Cbrt (V : Real) return Real is
      Third : constant Long_Float := 1.0 / 3.0;
      Y     : Real;
   begin
      if not Is_Finite (V) or else V = 0.0 then
         return V;
      end if;
      Y := Math."**" (abs V, Real (Third));
      --  Refine the power result without forming a cube that can overflow.
      for I in 1 .. 2 loop
         Y := Y - (Y - (abs V / Y) / Y) / 3.0;
      end loop;
      return Real'Copy_Sign (Y, V);
   end Cbrt;
   function Exp (V : Real) return Real
   is (Math.Exp (V));
   function Cos (V : Real) return Real
   is (if Is_Finite (V) then Math.Cos (V) else NaN);
   function Log (V : Real) return Real
   is (if V > 0.0 and then Is_Finite (V)
       then Real (Math64.Log (Long_Float (V)))
       elsif V = 0.0
       then -Infinity
       elsif V > 0.0
       then V
       else NaN);
   function C_Expm1 (V : Long_Float) return Long_Float;
   pragma Import (C, C_Expm1, "expm1");
   function C_Log1p (V : Long_Float) return Long_Float;
   pragma Import (C, C_Log1p, "log1p");
   function Expm1 (V : Real) return Real
   is (Real (C_Expm1 (Long_Float (V))));
   function Log1p (V : Real) return Real
   is (Real (C_Log1p (Long_Float (V))));
   function Atan (V : Real) return Real
   is (if Is_Nan (V) then V else Real (Math64.Arctan (Long_Float (V))));
   function Hypot (X, Y : Real) return Real is
      A : constant Long_Float := abs Long_Float (X);
      B : constant Long_Float := abs Long_Float (Y);
      M : constant Long_Float := Long_Float'Max (A, B);
      Q : constant Long_Float := Long_Float'Min (A, B) / M;
   begin
      if M = 0.0 or else M > Long_Float'Last then
         return Real (M);
      end if;
      return Real (M * Math64.Sqrt (1.0 + Q * Q));
   end Hypot;
end Ricemath_Optim_Small.Generic_Floats;
