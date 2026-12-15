with AUnit.Test_Fixtures;

--  Tests use IEEE arithmetic and fixture input outside SPARK.
package Check_Golden with SPARK_Mode => Off is
   type Fixture is new AUnit.Test_Fixtures.Test_Fixture with null record;
   procedure Float_Golden (T : in out Fixture);
   procedure Long_Golden (T : in out Fixture);
end Check_Golden;
