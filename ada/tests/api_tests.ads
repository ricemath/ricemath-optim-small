with AUnit.Test_Fixtures;

package API_Tests
  with SPARK_Mode => On
is
   type Fixture is new AUnit.Test_Fixtures.Test_Fixture with null record;
   procedure Check_API (Test : in out Fixture);
end API_Tests;
