with Ada.Unchecked_Conversion;
with Interfaces;
with System;

function Ricemath_Optim_Special (Quiet : Boolean) return Real
with SPARK_Mode => Off
is
   use type Interfaces.Unsigned_64;
   use type System.Bit_Order;
   type Bytes is array (1 .. Real'Size / 8) of Interfaces.Unsigned_8;
   function Convert is new Ada.Unchecked_Conversion (Bytes, Real);
   Bits : Interfaces.Unsigned_64 :=
     (if Real'Size = 32 then 16#7F80_0000# else 16#7FF0_0000_0000_0000#);
   Data : Bytes;
begin
   if Quiet then
      Bits :=
        Bits
        or (if Real'Size = 32 then 16#0040_0000# else 16#0008_0000_0000_0000#);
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
end Ricemath_Optim_Special;
