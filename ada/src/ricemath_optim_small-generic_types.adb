with Ada.Numerics.Generic_Elementary_Functions;
with Ada.Strings.Fixed;
with Ada.Text_IO;

package body Ricemath_Optim_Small.Generic_Types
  with SPARK_Mode => Off
is

   package Fns is new Ada.Numerics.Generic_Elementary_Functions (Real);
   Eps : constant Real := 2.0**(1 - Real'Machine_Mantissa);
   --  The Rust EPSILON of the type.

   package FIO is new Ada.Text_IO.Float_IO (Real);

   function Trim (N : Count) return String;
   function Trim (N : Count) return String is
   begin
      return Ada.Strings.Fixed.Trim (Count'Image (N), Ada.Strings.Left);
   end Trim;

   function Invalid (Name, Reason : String) return Error_Type is
   begin
      return
        (Kind   => Invalid_Input,
         Name   => Texts.To_Bounded_String (Name),
         Reason => Texts.To_Bounded_String (Reason));
   end Invalid;

   --  Digits and exponent of V (V > 0) with P significant digits.
   procedure Split
     (V : Real; P : Positive; Digits_Text : out String; Exp10 : out Integer);

   procedure Split
     (V : Real; P : Positive; Digits_Text : out String; Exp10 : out Integer)
   is
      Buf : String (1 .. P + 12);
      E   : Natural;
      K   : Natural := 0;
   begin
      FIO.Put (Buf, V, Aft => P - 1, Exp => 3);
      E := Ada.Strings.Fixed.Index (Buf, "E");
      for I in Buf'First .. E - 1 loop
         if Buf (I) in '0' .. '9' then
            K := K + 1;
            Digits_Text (Digits_Text'First + K - 1) := Buf (I);
         end if;
      end loop;
      Exp10 := Integer'Value (Buf (E + 1 .. Buf'Last));
   end Split;

   function Plain (D : String; E : Integer) return String;
   --  Plain decimal text of 0.d1d2... * 10**(E + 1), no exponent.

   function Plain (D : String; E : Integer) return String is
      N     : constant Integer := D'Length;
      Point : constant Integer := E + 1;
   begin
      if Point <= 0 then
         return "0." & String'[1 .. -Point => '0'] & D;
      elsif Point >= N then
         return D & String'[1 .. Point - N => '0'];
      else
         return
           D (D'First .. D'First + Point - 1)
           & "."
           & D (D'First + Point .. D'Last);
      end if;
   end Plain;

   function Image (V : Real) return String is
      Last_Digit : constant Positive := Real'Digits + 2;
   begin
      if V /= V then
         return "NaN";
      elsif V > Real'Last then
         return "inf";
      elsif V < -Real'Last then
         return "-inf";
      elsif V = 0.0 then
         return (if 1.0 / V < 0.0 then "-0" else "0");
      end if;
      for P in 2 .. Last_Digit loop
         declare
            D : String (1 .. P);
            E : Integer;
         begin
            Split (abs V, P, D, E);
            declare
               Back : constant Real :=
                 Real'Value
                   (D (1)
                    & "."
                    & D (2 .. P)
                    & "0E"
                    & Ada.Strings.Fixed.Trim
                        (Integer'Image (E), Ada.Strings.Left));
            begin
               if Back = abs V or else P = Last_Digit then
                  declare
                     Last : Positive := P;
                  begin
                     while Last > 1 and then D (Last) = '0' loop
                        Last := Last - 1;
                     end loop;
                     return
                       (if V < 0.0 then "-" else "")
                       & Plain (D (1 .. Last), E);
                  end;
               end if;
            end;
         end;
      end loop;
      return "";
   end Image;

   function Message (E : Error_Type) return String is
   begin
      case E.Kind is
         when Invalid_Input         =>
            return
              "invalid input "
              & Texts.To_String (E.Name)
              & ": "
              & Texts.To_String (E.Reason);

         when Non_Finite_Value      =>
            return
              "non-finite function value at the start ("
              & Trim (E.NF_Evaluations)
              & " evaluations)";

         when Iteration_Limit       =>
            return
              "limit reached after "
              & Trim (E.IL_Iterations)
              & " iterations and "
              & Trim (E.IL_Evaluations)
              & " evaluations, best value "
              & Image (E.Value);

         when Not_Positive_Definite =>
            return
              "matrix not positive definite at column "
              & Ada.Strings.Fixed.Trim
                  (Natural'Image (E.Column), Ada.Strings.Left);
      end case;
   end Message;

   function Default_Options return Options_Type is
      Root_Eps : constant Real := Fns.Sqrt (Eps);
   begin
      return
        (Xtol_Abs  => Root_Eps,
         Xtol_Rel  => Root_Eps,
         Ftol_Abs  => Eps,
         Ftol_Rel  => Eps,
         Gtol      => 0.0,
         Max_Iter  => Default_Max_Iter,
         Max_Evals => Default_Max_Evals);
   end Default_Options;

end Ricemath_Optim_Small.Generic_Types;
