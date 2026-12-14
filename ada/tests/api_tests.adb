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

         procedure Equal (Actual, Expected : String) is
         begin
            AUnit.Assertions.Assert
              (Actual = Expected, Actual & " /= " & Expected);
         end Equal;
      begin
         --  Given both real types, when constants are read, then Rust values match.
         Equal (Version, "0.1.1");
         AUnit.Assertions.Assert
           (Zero = 0.0 and One = 1.0 and Two = 2.0 and Half = 0.5,
            "exact constants");
         AUnit.Assertions.Assert
           (Epsilon = 2.0**(1 - Real'Machine_Mantissa)
            and Mantissa_Digits = Real'Machine_Mantissa
            and Max = Real'Last
            and Min_Positive = 2.0**(Real'Machine_Emin - 1),
            "IEEE constants");
         AUnit.Assertions.Assert
           (NaN /= NaN and Infinity > Max, "non-finite constants");
         --  Given each Rust error, when displayed, then the Rust text matches.
         Equal
           (Display ((Invalid_Input, 1, 14, "a", "must be finite")),
            "invalid input a: must be finite");
         Equal
           (Display ((Non_Finite_Value, 0, 0, 1)),
            "non-finite function value at the start (1 evaluations)");
         Equal
           (Display ((Iteration_Limit, 0, 0, 1.0, 0.5, 3, 5)),
            "limit reached after 3 iterations and 5 evaluations, best value 0.5");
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
