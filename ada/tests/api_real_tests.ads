--  Constant and display tests use floating-point arithmetic.

generic
   type Real is digits <>;
package API_Real_Tests with SPARK_Mode => Off is
   procedure Check;
end API_Real_Tests;
