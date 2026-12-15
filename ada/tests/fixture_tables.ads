with Ada.Containers.Vectors;
with Ada.Strings.Unbounded;

--  Test data parsing uses file input and floating-point values.

package Fixture_Tables
  with SPARK_Mode => Off
is
   Fixture_Error : exception;
   subtype Column is Positive range 1 .. 19;
   Func          : constant Column := 1;
   Problem       : constant Column := 2;
   X0            : constant Column := 6;
   Index         : constant Column := 11;
   Error         : constant Column := 12;
   Oracle        : constant Column := 13;
   Unit          : constant Column := 15;
   Scale         : constant Column := 16;
   K             : constant Column := 17;
   X             : constant Column := 18;
   Evals         : constant Column := 19;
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
