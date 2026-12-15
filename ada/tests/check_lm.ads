with AUnit.Test_Fixtures;

package Check_Lm
  with SPARK_Mode => Off
is
   --  Tests exercise floating-point arithmetic and fixture input.
   type Fixture is new AUnit.Test_Fixtures.Test_Fixture with null record;
   procedure Float_Lm (T : in out Fixture);
   procedure Long_Lm (T : in out Fixture);
end Check_Lm;
