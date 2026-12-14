with API_Real_Tests;

--  The AUnit checks call units with floating-point arithmetic.

package body API_Tests
  with SPARK_Mode => Off
is
   procedure Check_API (Test : in out Fixture) is
      pragma Unreferenced (Test);
      package Single_Tests is new API_Real_Tests (Float);
      package Double_Tests is new API_Real_Tests (Long_Float);
   begin
      Single_Tests.Check;
      Double_Tests.Check;
   end Check_API;
end API_Tests;
