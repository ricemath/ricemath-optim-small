with Ada.Characters.Handling;
with Ada.Text_IO;
with Ricemath_Optim_Small.Generic_Floats;

package body Fixture_Tables is
   use Ada.Strings.Unbounded;
   package F is new Ricemath_Optim_Small.Generic_Floats (Long_Float);
   Header : constant String :=
     "function"
     & ASCII.HT
     & "problem"
     & ASCII.HT
     & "variant"
     & ASCII.HT
     & "a"
     & ASCII.HT
     & "b"
     & ASCII.HT
     & "x0"
     & ASCII.HT
     & "xtol"
     & ASCII.HT
     & "ftol"
     & ASCII.HT
     & "max_evals"
     & ASCII.HT
     & "extra"
     & ASCII.HT
     & "index"
     & ASCII.HT
     & "error"
     & ASCII.HT
     & "o"
     & ASCII.HT
     & "o_dec"
     & ASCII.HT
     & "unit"
     & ASCII.HT
     & "scale"
     & ASCII.HT
     & "k"
     & ASCII.HT
     & "x"
     & ASCII.HT
     & "evals";
   procedure Bad (Line : Natural; Reason : String)
   with No_Return;
   procedure Bad (Line : Natural; Reason : String) is
   begin
      raise Fixture_Error with "line" & Natural'Image (Line) & ": " & Reason;
   end Bad;
   function Parse_Row (Text : String; Line : Positive) return Row is
      R     : Row;
      Start : Positive := Text'First;
      C     : Column := Column'First;
   begin
      R.Line := Line;
      for I in Text'Range loop
         if Text (I) = ASCII.HT then
            if C = Column'Last then
               Bad (Line, "too many fields");
            end if;
            R.Data (C) := To_Unbounded_String (Text (Start .. I - 1));
            C := Column'Succ (C);
            Start := I + 1;
         end if;
      end loop;
      if C /= Column'Last then
         Bad (Line, "missing fields");
      end if;
      R.Data (C) := To_Unbounded_String (Text (Start .. Text'Last));
      return R;
   end Parse_Row;
   function Read (Path : String) return Table is
      File       : Ada.Text_IO.File_Type;
      Result     : Table;
      Line       : Natural := 0;
      Has_Header : Boolean := False;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Raw  : constant String := Ada.Text_IO.Get_Line (File);
            Text : constant String :=
              (if Raw'Length > 0 and then Raw (Raw'Last) = ASCII.CR
               then Raw (Raw'First .. Raw'Last - 1)
               else Raw);
         begin
            Line := Line + 1;
            if Text'Length = 0 or else Text (Text'First) /= '#' then
               if not Has_Header then
                  if Text /= Header then
                     Bad (Line, "invalid header");
                  end if;
                  Has_Header := True;
               else
                  Result.Append (Parse_Row (Text, Line));
               end if;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      if not Has_Header then
         Bad (Line, "missing header");
      end if;
      return Result;
   exception
      when others =>
         if Ada.Text_IO.Is_Open (File) then
            Ada.Text_IO.Close (File);
         end if;
         raise;
   end Read;
   function Field (R : Row; C : Column) return String
   is (To_String (R.Data (C)));
   function Number (Text : String; Line : Natural := 0) return Long_Float is
      Lower : constant String := Ada.Characters.Handling.To_Lower (Text);
   begin
      if Lower = "-" or else Lower = "nan" then
         return F.NaN;
      elsif Lower = "inf" or else Lower = "+inf" then
         return F.Infinity;
      elsif Lower = "-inf" then
         return -F.Infinity;
      end if;
      return Long_Float'Value (Text);
   exception
      when Constraint_Error =>
         Bad (Line, "invalid number '" & Text & "'");
   end Number;
   function Number (R : Row; C : Column) return Long_Float
   is (Number (Field (R, C), R.Line));
   function Values (Text : String; Line : Natural := 0) return Numbers is
      Count : Natural := 1;
      Start : Positive := Text'First;
   begin
      if Text = "" or else Text = "-" then
         return [];
      end if;
      for C of Text loop
         if C = ',' then
            Count := Count + 1;
         end if;
      end loop;
      declare
         Result : Numbers (0 .. Count - 1);
         J      : Natural := 0;
      begin
         for I in Text'Range loop
            if Text (I) = ',' then
               Result (J) := Number (Text (Start .. I - 1), Line);
               J := J + 1;
               Start := I + 1;
            end if;
         end loop;
         Result (J) := Number (Text (Start .. Text'Last), Line);
         return Result;
      end;
   end Values;
end Fixture_Tables;
