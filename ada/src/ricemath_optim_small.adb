with Ada.Strings.Fixed;
with Ada.Text_IO;
with Ada.Unchecked_Conversion;
with Interfaces;
with System;

package body Ricemath_Optim_Small is
   use type Interfaces.Unsigned_8;
   use type Interfaces.Unsigned_64;
   use type Ricemath_Optim_Status.Error_Kind;
   use type System.Bit_Order;
   package Real_IO is new Ada.Text_IO.Float_IO (Real);

   function Special (Quiet : Boolean) return Real;

   function Special (Quiet : Boolean) return Real is
      type Bytes is array (1 .. Real'Size / 8) of Interfaces.Unsigned_8;
      function Convert is new Ada.Unchecked_Conversion (Bytes, Real);
      Bits : Interfaces.Unsigned_64 :=
        (if Real'Size = 32 then 16#7F80_0000# else 16#7FF0_0000_0000_0000#);
      Data : Bytes;
   begin
      if Quiet then
         Bits :=
           Bits
           or (if Real'Size = 32
               then 16#0040_0000#
               else 16#0008_0000_0000_0000#);
      end if;
      for J in Data'Range loop
         Data
           (if System.Default_Bit_Order = System.Low_Order_First
            then J
            else Data'Last + 1 - J) :=
           Interfaces.Unsigned_8 (Bits and 255);
         Bits := Interfaces.Shift_Right (Bits, 8);
      end loop;
      return Convert (Data);
   end Special;

   NaN      : constant Real := Special (True);
   Infinity : constant Real := Special (False);

   function Trim (Text : String) return String;
   function Expand (Text : String) return String;
   function Image (Value : Real) return String;

   function Trim (Text : String) return String
   is (Ada.Strings.Fixed.Trim (Text, Ada.Strings.Both));

   --  Expand the scientific notation into the fixed notation Rust displays.
   function Expand (Text : String) return String is
      E           : constant Positive := Ada.Strings.Fixed.Index (Text, "E");
      Exponent    : constant Integer :=
        Integer'Value (Text (E + 1 .. Text'Last));
      Digits_Text : String (1 .. E);
      Used        : Natural := 0;
      Point       : Integer;
      Negative    : constant Boolean := Text (Text'First) = '-';
   begin
      for C of Text (Text'First .. E - 1) loop
         if C in '0' .. '9' then
            Used := Used + 1;
            Digits_Text (Used) := C;
         end if;
      end loop;
      while Used > 1 and then Digits_Text (Used) = '0' loop
         Used := Used - 1;
      end loop;
      Point := 1 + Exponent;
      declare
         Sign : constant String := (if Negative then "-" else "");
         D    : constant String := Digits_Text (1 .. Used);
      begin
         if Point <= 0 then
            return Sign & "0." & String'(1 .. -Point => '0') & D;
         elsif Point >= Used then
            return Sign & D & String'(1 .. Point - Used => '0');
         else
            return Sign & D (1 .. Point) & "." & D (Point + 1 .. Used);
         end if;
      end;
   end Expand;

   function Image (Value : Real) return String is
      Text : String (1 .. 64);
   begin
      if Value /= Value then
         return "NaN";
      elsif Value > Max then
         return "inf";
      elsif Value < -Max then
         return "-inf";
      elsif Value = Zero then
         return (if Real'Copy_Sign (One, Value) < Zero then "-0" else "0");
      end if;
      for Precision in 1 .. (if Real'Size = 32 then 9 else 17) loop
         Real_IO.Put (Text, Value, Aft => Precision - 1, Exp => 4);
         if Real'Value (Text) = Value then
            return Expand (Trim (Text));
         end if;
      end loop;
      return Expand (Trim (Text));
   end Image;

   function Display (Item : Error) return String is
   begin
      case Item.Kind is
         when Invalid_Input         =>
            return "invalid input " & Item.Name & ": " & Item.Reason;

         when Non_Finite_Value      =>
            return
              "non-finite function value at the start ("
              & Trim (Count'Image (Item.Evaluations))
              & " evaluations)";

         when Iteration_Limit       =>
            return
              "limit reached after "
              & Trim (Count'Image (Item.Iterations))
              & " iterations and "
              & Trim (Count'Image (Item.Limit_Evaluations))
              & " evaluations, best value "
              & Image (Item.Value);

         when Not_Positive_Definite =>
            return
              "matrix not positive definite at column "
              & Trim (Natural'Image (Item.Column));
      end case;
   end Display;
end Ricemath_Optim_Small;
