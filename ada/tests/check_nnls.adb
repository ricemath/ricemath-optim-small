with Ada.Strings.Fixed;
with Ada.Strings.Unbounded;
with Ada.Text_IO;
with AUnit.Assertions;
with Fixture_Tables;
with Ricemath_Optim_Small;
with Ricemath_Optim_Small.Generic_Linalg;
with Ricemath_Optim_Small.Generic_Nnls;

package body Check_Nnls is
   use AUnit.Assertions;
   use Ada.Strings.Unbounded;
   use Ricemath_Optim_Small;

   Data_Path : constant String := "tests/data/nnls.tsv";

   generic
      type Real is digits <>;
   package Checks is
      procedure Run (Replay : Boolean);
   end Checks;

   package body Checks is
      package Ty is new Ricemath_Optim_Small.Generic_Types (Real);
      package L is new Ricemath_Optim_Small.Generic_Linalg (Real, Ty);
      package N is new Ricemath_Optim_Small.Generic_Nnls (Real, Ty, L);

      type Fields is array (1 .. 10) of Unbounded_String;

      --  One list of numbers separated by the given character.
      function Parse_List (Text : String; Sep : Character) return L.Vector;
      function Parse_List (Text : String; Sep : Character) return L.Vector is
         V     : L.Vector (0 .. Text'Length);
         Count : Natural := 0;
         First : Positive := Text'First;
      begin
         for I in Text'First .. Text'Last + 1 loop
            if I > Text'Last or else Text (I) = Sep then
               V (Count) :=
                 Real (Fixture_Tables.Number (Text (First .. I - 1)));
               Count := Count + 1;
               First := I + 1;
            end if;
         end loop;
         return V (0 .. Count - 1);
      end Parse_List;

      function Split (Line : String) return Fields;
      function Split (Line : String) return Fields is
         Result : Fields;
         K      : Positive := 1;
         First  : Positive := Line'First;
      begin
         for I in Line'First .. Line'Last + 1 loop
            if I > Line'Last or else Line (I) = ASCII.HT then
               Assert (K <= 10, "too many columns");
               Result (K) := To_Unbounded_String (Line (First .. I - 1));
               K := K + 1;
               First := I + 1;
            end if;
         end loop;
         Assert (K = 11, "columns in the reference file");
         return Result;
      end Split;

      procedure Close (Got, Want, Rel, Floor : Real; What : String);
      procedure Close (Got, Want, Rel, Floor : Real; What : String) is
      begin
         Assert (abs (Got - Want) <= Rel * abs (Want) + Floor, What);
      end Close;

      function Scale_Of
        (A : L.Vector; M, Cols : Natural; B : L.Vector) return Real;
      function Scale_Of
        (A : L.Vector; M, Cols : Natural; B : L.Vector) return Real
      is
         N1, S, Bm : Real := 0.0;
      begin
         Bm := 1.0;
         for J in 0 .. Cols - 1 loop
            S := 0.0;
            for I in 0 .. M - 1 loop
               S := S + abs A (I * Cols + J);
            end loop;
            N1 := Real'Max (N1, S);
         end loop;
         for I in 0 .. M - 1 loop
            Bm := Real'Max (Bm, abs B (I));
         end loop;
         return N1 * Bm;
      end Scale_Of;

      --  The optimality conditions, with w from the library.
      procedure Conditions
        (X, W : L.Vector; Cols : Natural; Scale : Real; What : String);
      procedure Conditions
        (X, W : L.Vector; Cols : Natural; Scale : Real; What : String) is
      begin
         for J in 0 .. Cols - 1 loop
            Assert (X (J) >= 0.0, What & ": x negative");
            if X (J) = 0.0 then
               Assert (W (J) <= 1.0E-9 * Scale, What & ": w at zero");
            else
               Assert (abs W (J) <= 1.0E-9 * Scale, What & ": w at free");
            end if;
         end loop;
      end Conditions;

      procedure Replay_Rows;
      procedure Replay_Rows is
         File  : Ada.Text_IO.File_Type;
         Seen  : Natural := 0;
         Bseen : Natural := 0;
      begin
         Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Data_Path);
         while not Ada.Text_IO.End_Of_File (File) loop
            declare
               Line : constant String := Ada.Text_IO.Get_Line (File);
            begin
               if Line'Length > 7
                 and then (Line (Line'First .. Line'First + 4)
                           = "nnls" & ASCII.HT
                           or else Line (Line'First .. Line'First + 7)
                                   = "bounded" & ASCII.HT)
               then
                  declare
                     F    : constant Fields := Split (Line);
                     Bnd  : constant Boolean := To_String (F (1)) = "bounded";
                     M    : constant Natural :=
                       Natural'Value (To_String (F (3)));
                     Cols : constant Natural :=
                       Natural'Value (To_String (F (4)));
                     A    : constant L.Vector :=
                       Parse_List (To_String (F (5)), ',');
                     B    : constant L.Vector :=
                       Parse_List (To_String (F (6)), ',');
                     Wx   : constant L.Vector :=
                       Parse_List (To_String (F (8)), ',');
                     Wr   : constant Real :=
                       Real (Fixture_Tables.Number (To_String (F (10))));
                     X    : L.Vector (0 .. Cols - 1) := [others => 0.0];
                     Work :
                       L.Vector
                         (0 .. Natural (N.Nnls_Work_Len (M, Cols)) - 1) :=
                         [others => 0.0];
                     Sc   : constant Real := Scale_Of (A, M, Cols, B);
                  begin
                     if Bnd then
                        declare
                           Lim  : constant String := To_String (F (7));
                           Semi : constant Natural :=
                             Ada.Strings.Fixed.Index (Lim, ";");
                           Lo   : constant L.Vector :=
                             Parse_List (Lim (Lim'First .. Semi - 1), ',');
                           Hi   : constant L.Vector :=
                             Parse_List (Lim (Semi + 1 .. Lim'Last), ',');
                           R    : constant N.Outcome :=
                             N.Bounded_Least_Squares
                               (A, M, Cols, B, Lo, Hi, X, Work);
                        begin
                           Assert (R.Ok, "bounded case " & To_String (F (2)));
                           for J in 0 .. Cols - 1 loop
                              Assert
                                (X (J) >= Lo (J) and then X (J) <= Hi (J),
                                 "inside bounds");
                              Close
                                (X (J), Wx (J), 1.0E-9, 1.0E-9, "bounded x");
                           end loop;
                           Close
                             (R.Residual_Norm,
                              Wr,
                              1.0E-9,
                              1.0E-12,
                              "bounded residual");
                           Bseen := Bseen + 1;
                        end;
                     else
                        declare
                           Ww : constant L.Vector :=
                             Parse_List (To_String (F (9)), ',');
                           R  : constant N.Outcome :=
                             N.Nnls (A, M, Cols, B, X, Work);
                           Mx : Real := 1.0;
                        begin
                           Assert (R.Ok, "nnls case " & To_String (F (2)));
                           for J in 0 .. Cols - 1 loop
                              Mx := Real'Max (Mx, abs Wx (J));
                           end loop;
                           for J in 0 .. Cols - 1 loop
                              Close
                                (X (J),
                                 Wx (J),
                                 1.0E-10,
                                 1.0E-10 * Mx,
                                 "nnls x");
                              Assert
                                (abs (Work (J) - Ww (J)) <= 1.0E-9 * Sc,
                                 "nnls w");
                           end loop;
                           Close
                             (R.Residual_Norm,
                              Wr,
                              1.0E-10,
                              1.0E-13 * Sc,
                              "nnls residual");
                           Conditions (X, Work, Cols, Sc, To_String (F (2)));
                           Seen := Seen + 1;
                        end;
                     end if;
                  end;
               end if;
            end;
         end loop;
         Ada.Text_IO.Close (File);
         Assert (Seen = 80, "nnls rows");
         Assert (Bseen = 363, "bounded rows");
      end Replay_Rows;

      procedure Small_Cases;
      procedure Small_Cases is
         A    : constant L.Vector := [1.0, 0.0, 1.0, 1.0, 1.0, 2.0];
         B    : constant L.Vector := [4.0, 2.0, 1.0];
         X    : L.Vector (0 .. 1) := [others => 0.0];
         Work : L.Vector (0 .. 39) := [others => 0.0];
         R    : N.Outcome := N.Nnls (A, 3, 2, B, X, Work);
      begin
         Assert (R.Ok, "small nnls");
         Close (X (0), 7.0 / 3.0, 1.0E-5, 0.0, "x0");
         Assert (X (1) = 0.0, "x1 at zero");
         Close (Work (1), -3.0, 1.0E-5, 0.0, "dual");
         Close
           (R.Residual_Norm, 2.160_246_899_469_287, 1.0E-5, 0.0, "residual");
         Assert (R.Free_Count = 1, "free count");
         R := N.Nnls_Weighted (A, 3, 2, B, [1.0, 2.0, 4.0], X, Work);
         Assert (R.Ok, "weighted");
         R :=
           N.Bounded_Least_Squares
             (A, 3, 2, B, [0.0, 0.0], [1.0, 1.0], X, Work);
         Assert (R.Ok and then X (0) = 1.0, "bounded at the upper bound");
         declare
            Cov    : L.Vector (0 .. 3) := [others => 9.0];
            Status : L.Status;
            A2     : constant L.Vector := [1.0, 0.0, 0.0, 1.0, 1.0, 1.0];
         begin
            N.Nnls_Covariance (A2, 3, 2, [1.0, 0.0], 2.0, Cov, Work, Status);
            Assert (Status.Ok, "covariance");
            Close (Cov (0), 1.0, 1.0E-5, 0.0, "cov");
            Assert (Cov (1) = 0.0 and then Cov (3) = 0.0, "zero rows");
            R :=
              N.Nnls_With_Sum_Constraint
                (A2, 3, 2, [0.9, 0.5, 1.2], 1.0, X, Work);
            Assert (R.Ok, "sum constraint");
            Assert (abs (X (0) + X (1) - 1.0) < 1.0E-3, "sum holds");
         end;
      end Small_Cases;

      procedure Invalid_Checks;
      procedure Invalid_Checks is
         A    : constant L.Vector := [1.0, 0.0, 0.0, 1.0];
         B    : constant L.Vector := [1.0, 1.0];
         X    : L.Vector (0 .. 1) := [others => 0.0];
         Work : L.Vector (0 .. 63) := [others => 0.0];
         R    : N.Outcome := N.Nnls (A, 0, 2, B, X, Work);
      begin
         Assert
           (not R.Ok
            and then R.Error.Kind = Invalid_Input
            and then Ty.Texts.To_String (R.Error.Name) = "m",
            "m is 0");
         R := N.Nnls (A, 2, 2, B, X, Work (0 .. 4));
         Assert
           (not R.Ok and then Ty.Texts.To_String (R.Error.Name) = "work",
            "short work");
         R := N.Nnls_Weighted (A, 2, 2, B, [1.0, 0.0], X, Work);
         Assert
           (not R.Ok and then Ty.Texts.To_String (R.Error.Name) = "sigma",
            "sigma");
         R :=
           N.Bounded_Least_Squares
             (A, 2, 2, B, [0.0, 2.0], [1.0, 1.0], X, Work);
         Assert
           (not R.Ok and then Ty.Texts.To_String (R.Error.Name) = "lower",
            "lower above upper");
      end Invalid_Checks;

      procedure Run (Replay : Boolean) is
      begin
         if Replay then
            Replay_Rows;
         end if;
         Small_Cases;
         Invalid_Checks;
      end Run;
   end Checks;

   package Long_Checks is new Checks (Long_Float);
   package Float_Checks is new Checks (Float);

   procedure Long_Nnls (T : in out Fixture) is
      pragma Unreferenced (T);
   begin
      Long_Checks.Run (True);
   end Long_Nnls;

   procedure Float_Nnls (T : in out Fixture) is
      pragma Unreferenced (T);
   begin
      Float_Checks.Run (False);
   end Float_Nnls;
end Check_Nnls;
