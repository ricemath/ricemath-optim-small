with AUnit.Test_Fixtures;

package Check_Helpers
  with SPARK_Mode => Off
is
   --  Tests exercise floating-point arithmetic and fixture input.
   type Fixture is new AUnit.Test_Fixtures.Test_Fixture with null record;
   procedure Float_Helpers (T : in out Fixture);
   procedure Long_Helpers (T : in out Fixture);
end Check_Helpers;
