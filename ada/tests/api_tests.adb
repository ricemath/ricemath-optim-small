with AUnit.Assertions;
with Ricemath_Optim_Small;

--  Tests use floating-point arithmetic and the AUnit runtime.

package body API_Tests
  with SPARK_Mode => Off
is
   procedure Check_API (Test : in out Fixture) is
      pragma Unreferenced (Test);
      generic
         type Real is digits <>;
      procedure Check;

      procedure Check is
         package API is new Ricemath_Optim_Small (Real);
         use API;
         procedure Equal (Actual, Expected : String);
         procedure Equal_Real (Actual, Expected : Real);
         procedure Check_Special (Not_Number, Positive_Infinity : Real);
         procedure Equal_Value (Value : Real; Expected : String);

         procedure Equal_Value (Value : Real; Expected : String) is
         begin
            Equal
              (Display ((Iteration_Limit, 0, 0, 0.0, Value, 0, Count'Last)),
               "limit reached after 0 iterations and 4294967295 evaluations, "
               & "best value "
               & Expected);
         end Equal_Value;

         procedure Equal_Real (Actual, Expected : Real) is
         begin
            AUnit.Assertions.Assert (Actual = Expected, "real constant");
         end Equal_Real;

         procedure Check_Special (Not_Number, Positive_Infinity : Real) is
         begin
            AUnit.Assertions.Assert
              (Not_Number /= Not_Number and Positive_Infinity > Max,
               "non-finite constants");
         end Check_Special;

         procedure Equal (Actual, Expected : String) is
         begin
            AUnit.Assertions.Assert
              (Actual = Expected, Actual & " /= " & Expected);
         end Equal;
      begin
         --  Given both real types, read the Rust constants.
         Equal (Version, "0.1.1");
         Equal_Real (Zero, 0.0);
         Equal_Real (One, 1.0);
         Equal_Real (Two, 2.0);
         Equal_Real (Half, 0.5);
         Equal_Real (Epsilon, 2.0**(1 - Real'Machine_Mantissa));
         Equal_Real (Max, Real'Last);
         Equal_Real (Min_Positive, 2.0**(Real'Machine_Emin - 1));
         AUnit.Assertions.Assert
           (Mantissa_Digits = Real'Machine_Mantissa, "mantissa");
         Check_Special (NaN, Infinity);
         --  Given extreme and signed values, retain Rust display spelling.
         Equal_Value (0.0, "0");
         Equal_Value (-0.0, "-0");
         Equal_Value (-1.25, "-1.25");
         Equal_Value (1.0E20, "100000000000000000000");
         Equal_Value (1.0E-10, "0.0000000001");
         Equal_Value
           (Max,
            (if Real'Size = 32
             then "34028235" & String'(1 .. 31 => '0')
             else "17976931348623157" & String'(1 .. 292 => '0')));
         Equal_Value (NaN, "NaN");
         Equal_Value (Infinity, "inf");
         Equal_Value (-Infinity, "-inf");
         Equal (Display ((Invalid_Input, 0, 0, "", "")), "invalid input : ");
         --  Given each Rust error, display the same text.
         Equal
           (Display ((Invalid_Input, 1, 14, "a", "must be finite")),
            "invalid input a: must be finite");
         Equal
           (Display ((Non_Finite_Value, 0, 0, 1)),
            "non-finite function value at the start (1 evaluations)");
         Equal
           (Display ((Iteration_Limit, 0, 0, 1.0, 0.5, 3, 5)),
            "limit reached after 3 iterations and 5 evaluations, "
            & "best value 0.5");
         Equal
           (Display ((Not_Positive_Definite, 0, 0, 2)),
            "matrix not positive definite at column 2");
      end Check;
      procedure Check_Float is new Check (Float);
      procedure Check_Long_Float is new Check (Long_Float);
   begin
      Check_Float;
      Check_Long_Float;
   end Check_API;
end API_Tests;
