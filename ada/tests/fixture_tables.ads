with Ada.Containers.Vectors;
with Ada.Strings.Unbounded;

--  Test data parsing uses file input and floating-point values.

package Fixture_Tables
  with SPARK_Mode => Off
is
   Fixture_Error : exception;
   type Column is
     (Function_Col,
      Problem_Col,
      Variant_Col,
      A_Col,
      B_Col,
      X0_Col,
      Xtol_Col,
      Ftol_Col,
      Max_Evals_Col,
      Extra_Col,
      Index_Col,
      Error_Col,
      Oracle_Col,
      Decimal_Col,
      Unit_Col,
      Scale_Col,
      K_Col,
      X_Col,
      Evals_Col);
   type Fields is array (Column) of Ada.Strings.Unbounded.Unbounded_String;
   type Row is record
      Data : Fields;
      Line : Natural := 0;
   end record;
   package Tables is new Ada.Containers.Vectors (Positive, Row);
   subtype Table is Tables.Vector;
   type Numbers is array (Natural range <>) of Long_Float;
   function Parse_Row (Text : String; Line : Positive) return Row;
   function Read (Path : String) return Table;
   function Field (R : Row; C : Column) return String;
   function Number (Text : String; Line : Natural := 0) return Long_Float;
   function Number (R : Row; C : Column) return Long_Float;
   function Values (Text : String; Line : Natural := 0) return Numbers;
end Fixture_Tables;
