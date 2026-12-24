with Ada.Strings;
with Ada.Strings.Fixed;
with Ricemath_Optim_Small;
with Ricemath_Optim_Small.Generic_Calibration;
with Ricemath_Optim_Small.Generic_Linalg;
with Ricemath_Optim_Small.Generic_Lm;

package body Calibration_Example is
   package Types is new Ricemath_Optim_Small.Generic_Types (Long_Float);
   package L is new Ricemath_Optim_Small.Generic_Linalg (Long_Float, Types);
   package M is new Ricemath_Optim_Small.Generic_Lm (Long_Float, Types, L);
   package Cal is new
     Ricemath_Optim_Small.Generic_Calibration (Long_Float, Types, L, M);

   function Micro (V : Long_Float) return String;
   function Micro (V : Long_Float) return String is
      Digits_Text : constant String :=
        Ada.Strings.Fixed.Trim
          (Long_Long_Integer'Image
             (Long_Long_Integer (Long_Float'Rounding (V * 1.0E6))),
           Ada.Strings.Left);
   begin
      return
        Digits_Text (Digits_Text'First .. Digits_Text'Last - 6)
        & "." & Digits_Text (Digits_Text'Last - 5 .. Digits_Text'Last);
   end Micro;

   procedure Run (Put : not null access procedure (Line : String)) is
      P : constant L.Vector := [0.1, 1.3, 0.7, 4.0];
      Y : constant Types.Result := Cal.Curve_Value (Cal.Logistic_4, P, 2.5);
      X : constant Types.Result :=
        Cal.Curve_Inverse (Cal.Logistic_4, P, Y.Value);
      E : constant Types.Result := Cal.Curve_Inverse (Cal.Logistic_4, P, 5.0);
   begin
      if X.Ok and then not E.Ok then
         Put
           ("x = " & Micro (X.Value) & ", error = " & Types.Message (E.Error));
      end if;
   end Run;
end Calibration_Example;
