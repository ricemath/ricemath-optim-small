with AUnit.Test_Fixtures;

package Check_Linalg
  with SPARK_Mode => Off
is
   --  Tests exercise floating-point arithmetic and fixture input.
   type Fixture is new AUnit.Test_Fixtures.Test_Fixture with null record;
   procedure Float_Linalg (T : in out Fixture);
   procedure Long_Linalg (T : in out Fixture);
end Check_Linalg;
