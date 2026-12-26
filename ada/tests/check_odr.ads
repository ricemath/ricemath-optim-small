with AUnit.Test_Fixtures;

package Check_Odr
  with SPARK_Mode => Off
is
   --  Tests exercise floating-point arithmetic and reference input.
   type Fixture is new AUnit.Test_Fixtures.Test_Fixture with null record;
   procedure Float_Odr (T : in out Fixture);
   procedure Long_Odr (T : in out Fixture);
end Check_Odr;
