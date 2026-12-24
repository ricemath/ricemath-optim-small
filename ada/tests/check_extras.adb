with Ada.Containers.Indefinite_Vectors;
with Ada.Text_IO;
with AUnit.Assertions;
with Fixture_Tables;
with Ricemath_Optim_Small;
with Ricemath_Optim_Small.Generic_Covariance;
with Ricemath_Optim_Small.Generic_Diff;
with Ricemath_Optim_Small.Generic_Floats;
with Ricemath_Optim_Small.Generic_Linalg;

package body Check_Extras is
   use AUnit.Assertions;
   use Ricemath_Optim_Small;
   package Strings is new Ada.Containers.Indefinite_Vectors (Positive, String);
   function Split (Text : String; Sep : Character) return Strings.Vector;
   function Split (Text : String; Sep : Character) return Strings.Vector is
      Result : Strings.Vector;
      First  : Positive := Text'First;
   begin
      for I in Text'First .. Text'Last + 1 loop
         if I > Text'Last or else Text (I) = Sep then
            Result.Append (Text (First .. I - 1));
            First := I + 1;
         end if;
      end loop;
      return Result;
   end Split;
   --  Data rows of a table file: no comment lines, no header line.
   function Rows (Path : String) return Strings.Vector;
   function Rows (Path : String) return Strings.Vector is
      File   : Ada.Text_IO.File_Type;
      Result : Strings.Vector;
      Header : Boolean := True;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
         begin
            if Line'Length > 0 and then Line (Line'First) /= '#' then
               if Header then
                  Header := False;
               else
                  Result.Append (Line);
               end if;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      return Result;
   end Rows;
   function Num (Text : String) return Long_Float
   is (Fixture_Tables.Number (Text));
   generic
      type Real is digits <>;
   package Checks is
      procedure Run (T : in out Fixture);
   end Checks;
   package body Checks is
      package F is new Ricemath_Optim_Small.Generic_Floats (Real);
      package Types is new Ricemath_Optim_Small.Generic_Types (Real);
      package L is new Ricemath_Optim_Small.Generic_Linalg (Real, Types);
      package D is new Ricemath_Optim_Small.Generic_Diff (Real, Types, L);
      package C is new
        Ricemath_Optim_Small.Generic_Covariance (Real, Types, L);
      use type L.Vector;
      Suffix     : constant String :=
        (if Real'Machine_Mantissa = 24 then "_f32.tsv" else ".tsv");
      Calls      : Natural := 0;
      Current    : String (1 .. 10) := "sphere3   ";
      function Vec (Text : String) return L.Vector;
      function Vec (Text : String) return L.Vector is
         Parts : constant Strings.Vector := Split (Text, ',');
         V     : L.Vector (0 .. Natural (Parts.Length) - 1);
      begin
         for I in V'Range loop
            V (I) := Real (Num (Parts (I + 1)));
         end loop;
         return V;
      end Vec;
      function Sq (V : Real) return Real
      is (V * V);
      function Objective (X : L.Vector) return Real;
      function Objective (X : L.Vector) return Real is
         A : constant Real := X (0);
         B : constant Real := (if X'Length > 1 then X (1) else 0.0);
         S : Real := 0.0;
      begin
         Calls := Calls + 1;
         if Current (1 .. 7) = "sphere3" then
            return Sq (A - 1.0) + Sq (B + 2.0) + Sq (X (2) - 0.5);
         elsif Current (1 .. 10) = "rosenbrock" then
            return 100.0 * Sq (B - A * A) + Sq (1.0 - A);
         elsif Current (1 .. 5) = "beale" then
            return
              Sq (1.5 - A + A * B)
              + Sq (2.25 - A + A * (B * B))
              + Sq (2.625 - A + A * (B * B * B));
         elsif Current (1 .. 5) = "booth" then
            return Sq (A + 2.0 * B - 7.0) + Sq (2.0 * A + B - 5.0);
         end if;
         --  ellipse4
         declare
            W  : constant array (0 .. 3) of Real := [1.0, 10.0, 100.0, 1000.0];
            Tc : constant array (0 .. 3) of Real := [1.0, -1.0, 2.0, 0.5];
         begin
            for I in 0 .. 3 loop
               S := S + W (I) * Sq (X (I) - Tc (I));
            end loop;
            return S;
         end;
      end Objective;
      --  The Richardson table uses the sum of squares for sphere3.
      function Problem_R (X : L.Vector) return Real;
      function Problem_R (X : L.Vector) return Real is
         S : Real := 0.0;
      begin
         Calls := Calls + 1;
         if Current (1 .. 7) = "sphere3" then
            for V of X loop
               S := S + V * V;
            end loop;
            return S;
         end if;
         Calls := Calls - 1;
         return Objective (X);
      end Problem_R;
      Along_Base : L.Vector (0 .. 3);
      Along_J    : Natural := 0;
      Along_N    : Natural := 0;
      function Along (V : Real) return Real;
      function Along (V : Real) return Real is
         S : L.Vector := Along_Base (0 .. Along_N - 1);
      begin
         S (Along_J) := V;
         return Problem_R (S);
      end Along;
      procedure Select_Problem (Name : String);
      procedure Select_Problem (Name : String) is
      begin
         Current := [others => ' '];
         Current (1 .. Name'Length) := Name;
      end Select_Problem;
      function Cube (X : Real) return Real
      is (X * X * X);
      function Nan_Fn (X : L.Vector) return Real;
      function Nan_Fn (X : L.Vector) return Real is
         pragma Unreferenced (X);
      begin
         Calls := Calls + 1;
         return F.NaN;
      end Nan_Fn;
      procedure Close (Got, Want, Bound : Real; What : String);
      procedure Close (Got, Want, Bound : Real; What : String) is
      begin
         Assert
           (abs (Got - Want) <= Bound, What & ": got " & Real'Image (Got));
      end Close;
      procedure Gradient_Fd_Table;
      procedure Gradient_Fd_Table is
         Table : constant Fixture_Tables.Table :=
           Fixture_Tables.Read ("tests/fixtures/cases" & Suffix);
         Seen  : Natural := 0;
      begin
         for R of Table loop
            declare
               use Fixture_Tables;
               Name : constant String := Field (R, Fixture_Tables.Problem);
            begin
               if Field (R, Func) = "gradient_fd"
                 and then Field (R, Fixture_Tables.Error) = "-"
                 and then Name
                          in "sphere3"
                           | "rosenbrock"
                           | "beale"
                           | "booth"
                           | "ellipse4"
               then
                  declare
                     X   : L.Vector := Vec (Field (R, X0));
                     G   : L.Vector (0 .. X'Last) := [others => F.NaN];
                     I   : constant Natural :=
                       Natural'Value (Field (R, Index));
                     U   : constant Real :=
                       (if Field (R, Unit) = "eps" then F.Epsilon else 1.0);
                     Res : D.Eval_Result;
                  begin
                     Select_Problem (Name);
                     Res := D.Gradient_FD (Objective'Access, X, G);
                     Assert
                       (Res.Ok and then Res.Evaluations = Count (2 * X'Length),
                        "gradient_fd evaluations");
                     Close
                       (G (I),
                        Real (Number (R, Oracle)),
                        Real (Number (R, K)) * U * Real (Number (R, Scale)),
                        "gradient_fd line" & Natural'Image (R.Line));
                     Seen := Seen + 1;
                  end;
               end if;
            end;
         end loop;
         Assert (Seen = 26, "gradient_fd rows replayed");
      end Gradient_Fd_Table;
      procedure Richardson_Table;
      procedure Richardson_Table is
         Seen : Natural := 0;
      begin
         for Line of Rows ("tests/data/gradient_richardson" & Suffix) loop
            declare
               P : constant Strings.Vector := Split (Line, ASCII.HT);
            begin
               if P (1) = "gradient_richardson" then
                  declare
                     X   : L.Vector := Vec (P (3));
                     G   : L.Vector (0 .. X'Last) := [others => F.NaN];
                     Idx : constant Strings.Vector := Split (P (4), ',');
                     O   : constant L.Vector := Vec (P (5));
                     Kk  : constant L.Vector := Vec (P (6));
                     Sc  : constant L.Vector := Vec (P (7));
                     Res : D.Eval_Result;
                  begin
                     Select_Problem (P (2));
                     Calls := 0;
                     Res := D.Gradient_Richardson (Problem_R'Access, X, G);
                     Assert
                       (Res.Ok
                        and then Res.Evaluations = Count (4 * X'Length)
                        and then Calls = 4 * X'Length,
                        "richardson count");
                     for J in 1 .. Natural (Idx.Length) loop
                        Close
                          (G (Integer'Value (Idx (J))),
                           O (J - 1),
                           Kk (J - 1) * F.Epsilon * Sc (J - 1),
                           "gradient_richardson");
                        --  The scalar form gives the same value.
                        Along_N := X'Length;
                        Along_Base (0 .. Along_N - 1) := Vec (P (3));
                        Along_J := Integer'Value (Idx (J));
                        declare
                           Sc_Res : constant D.Derivative_Result :=
                             D.Derivative_Richardson
                               (Along'Access, Along_Base (Along_J));
                        begin
                           Assert
                             (Sc_Res.Ok
                              and then Sc_Res.Evaluations = 4
                              and then Sc_Res.Value = G (Along_J),
                              "derivative_richardson equals gradient");
                        end;
                     end loop;
                     Seen := Seen + 1;
                  end;
               end if;
            end;
         end loop;
         Assert (Seen = 6, "richardson rows replayed");
      end Richardson_Table;
      procedure Hessian_Table;
      procedure Hessian_Table is
         Seen : Natural := 0;
      begin
         for Line of Rows ("tests/data/hessian_fd" & Suffix) loop
            declare
               P : constant Strings.Vector := Split (Line, ASCII.HT);
            begin
               if P (1) in "hessian_fd" | "evaluations" then
                  declare
                     X   : L.Vector := Vec (P (3));
                     N   : constant Natural := X'Length;
                     H   : L.Vector (0 .. N * N) := [others => F.NaN];
                     Res : D.Eval_Result;
                  begin
                     Select_Problem (P (2));
                     Calls := 0;
                     Res := D.Hessian_FD (Objective'Access, X, H);
                     Assert
                       (Res.Ok
                        and then Natural (Res.Evaluations) = Calls
                        and then F.Is_Nan (H (N * N)),
                        "hessian count");
                     if P (1) = "evaluations" then
                        Assert
                          (Res.Evaluations = Count (Num (P (6))),
                           "hessian evaluations");
                     else
                        declare
                           O  : constant L.Vector := Vec (P (6));
                           Kk : constant L.Vector := Vec (P (7));
                           Sc : constant L.Vector := Vec (P (8));
                        begin
                           for E in 0 .. N * N - 1 loop
                              Close
                                (H (E),
                                 O (E),
                                 Kk (E) * F.Sqrt (F.Epsilon) * Sc (E),
                                 "hessian_fd " & P.Element (2));
                           end loop;
                        end;
                     end if;
                     Seen := Seen + 1;
                  end;
               end if;
            end;
         end loop;
         Assert (Seen = 40, "hessian rows replayed");
      end Hessian_Table;
      procedure Covariance_Table;
      procedure Covariance_Table is
         Seen : Natural := 0;
      begin
         for Line of Rows ("tests/data/covariance_extras" & Suffix) loop
            declare
               P        : constant Strings.Vector := Split (Line, ASCII.HT);
               In_Parts : Strings.Vector;
               St       : L.Status;
            begin
               if P (1) /= "error" then
                  In_Parts := Split (P (3), ';');
                  declare
                     O     : constant L.Vector := Vec (P (5));
                     Kk    : constant Real :=
                       Real (Num (Split (P (6), ',') (1)));
                     Sc    : constant L.Vector := Vec (P (7));
                     Nn    : constant Natural :=
                       (if P (1) = "covariance_unscaled"
                        then Natural'Value (In_Parts (2))
                        else Natural'Value (In_Parts (1)));
                     Out_V : L.Vector (0 .. Nn * Nn) := [others => F.NaN];
                  begin
                     if P (1) = "covariance_unscaled" then
                        declare
                           M    : constant Natural :=
                             Natural'Value (In_Parts (1));
                           Jac  : constant L.Vector := Vec (In_Parts (3));
                           Work : constant L.Vector (0 .. Nn * Nn + Nn - 1) :=
                             [others => F.NaN];
                        begin
                           C.Covariance_Unscaled (Jac, M, Nn, Out_V, Work, St);
                        end;
                     elsif P (1) = "standard_errors" then
                        C.Standard_Errors (Vec (In_Parts (2)), Nn, Out_V, St);
                     else
                        C.Correlation (Vec (In_Parts (2)), Nn, Out_V, St);
                     end if;
                     Assert (St.Ok, "covariance extras ok");
                     for E in O'Range loop
                        Close
                          (Out_V (E),
                           O (E),
                           Kk * F.Epsilon * Sc (if E <= Sc'Last then E else 0),
                           P.Element (1) & " " & P.Element (2));
                     end loop;
                     Seen := Seen + 1;
                  end;
               end if;
            end;
         end loop;
         Assert (Seen = 30, "covariance rows replayed");
      end Covariance_Table;
      procedure Invalid_Inputs;
      procedure Invalid_Inputs is
         X0    : L.Vector := [1.0, 2.0];
         G     : L.Vector (0 .. 1) := [others => 0.0];
         Empty : L.Vector (0 .. -1);
         Hs    : L.Vector (0 .. 3) := [others => 0.0];
         R     : D.Eval_Result;
         S     : L.Status;
         Se    : L.Vector (0 .. 1) := [others => F.NaN];
         Co    : constant L.Vector (0 .. 3) := [1.0, 0.0, 0.0, -1.0];
      begin
         Calls := 0;
         R := D.Gradient_FD (Nan_Fn'Access, X0, G);
         Assert
           (not R.Ok
            and then R.Error.Kind = Non_Finite_Value
            and then R.Error.NF_Evaluations = 2
            and then Calls = 2
            and then X0 = [1.0, 2.0],
            "gradient_fd NaN sample");
         R := D.Gradient_Richardson (Nan_Fn'Access, X0, G);
         Assert
           (not R.Ok and then R.Error.NF_Evaluations = 2,
            "gradient_richardson NaN sample");
         R := D.Hessian_FD (Nan_Fn'Access, X0, Hs);
         Assert
           (not R.Ok and then R.Error.NF_Evaluations = 1,
            "hessian_fd NaN start");
         R := D.Gradient_FD (Objective'Access, X0, G (0 .. 0));
         Assert
           (not R.Ok
            and then Types.Message (R.Error)
                     = "invalid input g: must hold at least x.len() entries",
            "gradient_fd short g");
         R := D.Hessian_FD (Objective'Access, X0, G (0 .. 2 - 1 - 1));
         Assert
           (not R.Ok and then R.Error.Kind = Invalid_Input,
            "hessian_fd short hess");
         X0 := [F.NaN, 1.0];
         R := D.Gradient_Richardson (Objective'Access, X0, G);
         Assert
           (not R.Ok and then R.Error.Kind = Invalid_Input,
            "gradient_richardson NaN x");
         Assert
           (not D.Derivative_Richardson (Cube'Access, F.Infinity).Ok,
            "derivative_richardson infinite x");
         Assert
           (D.Derivative_Richardson (Cube'Access, 2.0).Ok,
            "derivative_richardson cube");
         Close
           (D.Derivative_Richardson (Cube'Access, 2.0).Value,
            12.0,
            (if Real'Machine_Mantissa = 24 then 1.0E-1 else 1.0E-6),
            "derivative_richardson value");
         C.Standard_Errors (Co, 2, Se, S);
         Assert
           (not S.Ok
            and then Types.Message (S.Error)
                     = "invalid input cov: "
                       & "diagonal must be finite and nonnegative"
            and then F.Is_Nan (Se (0)),
            "standard_errors negative");
         C.Correlation (Co, 2, Se, S);
         Assert
           (not S.Ok and then S.Error.Kind = Invalid_Input,
            "correlation short corr");
         C.Standard_Errors (Empty, 0, Se, S);
         Assert (not S.Ok, "standard_errors n = 0");
         C.Correlation ([1.0, 0.0, 0.0, 0.0], 2, Se (0 .. 1), S);
         Assert (not S.Ok, "correlation zero diagonal");
      end Invalid_Inputs;
      procedure Run (T : in out Fixture) is
         pragma Unreferenced (T);
      begin
         Gradient_Fd_Table;
         Richardson_Table;
         Hessian_Table;
         Covariance_Table;
         Invalid_Inputs;
      end Run;
   end Checks;
   package Float_Check is new Checks (Float);
   package Long_Check is new Checks (Long_Float);
   procedure Float_Extras (T : in out Fixture) renames Float_Check.Run;
   procedure Long_Extras (T : in out Fixture) renames Long_Check.Run;
end Check_Extras;
