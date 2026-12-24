with AUnit.Test_Fixtures;

package Check_Doc
  with SPARK_Mode => Off
is
   type Fixture is new AUnit.Test_Fixtures.Test_Fixture with null record;
   procedure Example_Matches_Page (T : in out Fixture);
   procedure Calibration_Example_Matches_Page (T : in out Fixture);
   procedure Functions_In_Page (T : in out Fixture);
   procedure Alire_Fields (T : in out Fixture);
end Check_Doc;
