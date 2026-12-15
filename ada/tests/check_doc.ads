with AUnit.Test_Fixtures;

package Check_Doc
  with SPARK_Mode => Off
is
   --  Tests read docs/ada.md and ada/alire.toml, so they use file input.
   type Fixture is new AUnit.Test_Fixtures.Test_Fixture with null record;
   procedure Example_Matches_Page (T : in out Fixture);
   procedure Functions_In_Page (T : in out Fixture);
   procedure Alire_Fields (T : in out Fixture);
end Check_Doc;
