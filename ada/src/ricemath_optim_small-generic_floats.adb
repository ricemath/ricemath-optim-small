with Ada.Numerics.Generic_Elementary_Functions;

package body Ricemath_Optim_Small.Generic_Floats is
   package Math is new Ada.Numerics.Generic_Elementary_Functions (Real);
   function Infinity return Real is
      V : Real := Real'Last;
      pragma Volatile (V);
   begin
      V := V * V;
      return V;
   end Infinity;
   function NaN return Real is
      V : constant Real := Infinity;
   begin
      return V - V;
   end NaN;
   function From_F64 (V : Long_Float) return Real is
   begin
      if V > Long_Float (Real'Last) then
         return Infinity;
      elsif V < -Long_Float (Real'Last) then
         return -Infinity;
      end if;
      return Real (V);
   end From_F64;
   function From_U32 (V : Count) return Real
   is (From_F64 (Long_Float (V)));
   function From_Len (N : Long_Long_Integer) return Real
   is (From_F64 (Long_Float (Long_Long_Integer'Min (N, 4_294_967_295))));
   function To_F64 (V : Real) return Long_Float
   is (Long_Float (V));
   function Absolute (V : Real) return Real
   is (abs V);
   function Min (X, Y : Real) return Real
   is (if X < Y then X else Y);
   function Max (X, Y : Real) return Real
   is (if X > Y then X else Y);
   function Is_Nan (V : Real) return Boolean
   is (V /= V);
   function Is_Finite (V : Real) return Boolean
   is (V >= -Real'Last and then V <= Real'Last);
   function Sqrt (V : Real) return Real is
   begin
      if Is_Nan (V) or else V < 0.0 then
         return NaN;
      elsif not Is_Finite (V) or else V = 0.0 then
         return V;
      end if;
      return Math.Sqrt (V);
   end Sqrt;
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
   function Exp (V : Real) return Real is
   begin
      if Is_Nan (V) then
         return V;
      elsif V > Math.Log (Real'Last) then
         return Infinity;
      elsif V < -Math.Log (Real'Last) * 2.0 then
         return 0.0;
      end if;
      return Math.Exp (V);
   exception
      when Constraint_Error =>
         return Infinity;
   end Exp;
   function Cos (V : Real) return Real is
   begin
      if not Is_Finite (V) then
         return NaN;
      end if;
      return Math.Cos (V);
   end Cos;
end Ricemath_Optim_Small.Generic_Floats;
