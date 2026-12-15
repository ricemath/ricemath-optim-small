with Ada.Strings.Fixed;
with Ricemath_Optim_Small;
with Ricemath_Optim_Small.Generic_Golden;
with Ricemath_Optim_Small.Generic_Nelder_Mead;

package body Optim_Example is
   package Types is new Ricemath_Optim_Small.Generic_Types (Long_Float);
   package Golden is new
     Ricemath_Optim_Small.Generic_Golden (Long_Float, Types);
   package Simplex is new
     Ricemath_Optim_Small.Generic_Nelder_Mead (Long_Float, Types);

   function Parabola (X : Long_Float) return Long_Float
   is ((X - 2.0) * (X - 2.0));

   function Bowl (X : Simplex.Vector) return Long_Float
   is ((X (0) - 1.0) ** 2 + (X (1) + 3.0) ** 2);

   function Milli (V : Long_Float) return String;
   function Milli (V : Long_Float) return String is
      Text : constant String :=
        Ada.Strings.Fixed.Trim (Integer'Image (Integer (V * 1000.0)), Ada.Strings.Left);
   begin
      return Text;
   end Milli;

   procedure Run (Put : not null access procedure (Line : String)) is
      Options : constant Types.Options_Type := Types.Default_Options;
      Worse   : constant Types.Options_Type :=
        (Options with delta Xtol_Abs => -1.0);
      Line    : constant Golden.Scalar_Result :=
        Golden.Golden (Parabola'Access, 0.0, 5.0, Options);
      X       : Simplex.Vector := [0 => 0.0, 1 => 0.0];
      Work    : Simplex.Vector (0 .. Natural (Simplex.Work_Len (2)) - 1) :=
        [others => 0.0];
      Fit     : constant Simplex.Fit_Result :=
        Simplex.Nelder_Mead (Bowl'Access, X, Options, Work);
      Bad     : constant Golden.Scalar_Result :=
        Golden.Golden (Parabola'Access, 0.0, 5.0, Worse);
   begin
      if Line.Ok then
         Put ("golden: x = " & Milli (Line.Item.X) & " / 1000");
      end if;
      if Fit.Ok then
         Put
           ("nelder_mead: x = " & Milli (X (0)) & " / 1000, y = " &
            Milli (X (1)) & " / 1000");
      end if;
      if not Bad.Ok then
         Put ("error: " & Types.Message (Bad.Error));
      end if;
   end Run;
end Optim_Example;
