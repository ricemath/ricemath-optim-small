with Ada.Containers.Vectors;
with Ada.Strings.Unbounded;

--  Test data parsing uses file input and floating-point values.

package Fixture_Tables
  with SPARK_Mode => Off
is
   Fixture_Error : exception;
   type Column is
     (Func,
      Problem,
      Variant,
      A,
      B,
      X0,
      Xtol,
      Ftol,
      Max_Evals,
      Extra,
      Index,
      Error,
      Oracle,
      Decimal,
      Unit,
      Scale,
      K,
      X,
      Evals);
   type Fields is array (Column) of Ada.Strings.Unbounded.Unbounded_String;
   type Row is record
      Data : Fields;
      Line : Natural := 0;
   end record;
   package Tables is new Ada.Containers.Vectors (Positive, Row);
   subtype Table is Tables.Vector;
   function Parse_Row
     (Text : String; Line : Positive; Separator : Character := ASCII.HT)
      return Row;
   function Read (Path : String) return Table;
   function Field (R : Row; C : Column) return String;
   function Number (Text : String; Line : Natural := 0) return Long_Float;
   function Number (R : Row; C : Column) return Long_Float;
end Fixture_Tables;
