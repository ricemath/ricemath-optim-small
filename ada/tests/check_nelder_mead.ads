with AUnit.Test_Fixtures;

package Check_Nelder_Mead
  with SPARK_Mode => Off
is
   --  Tests exercise floating-point arithmetic and fixture input.
   type Fixture is new AUnit.Test_Fixtures.Test_Fixture with null record;
   procedure Float_Nelder_Mead (T : in out Fixture);
   procedure Long_Nelder_Mead (T : in out Fixture);
end Check_Nelder_Mead;
