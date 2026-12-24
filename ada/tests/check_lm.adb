with Ada.Text_IO;
with Fixture_Tables;
with Fixture_Replay;
with Ricemath_Optim_Small;
with Ricemath_Optim_Small.Generic_Floats;
with Ricemath_Optim_Small.Generic_Linalg;
with Ricemath_Optim_Small.Generic_Lm;

package body Check_Lm is
   use Fixture_Tables;
   use Ricemath_Optim_Small;
   generic
      type Real is digits <>;
   package Checks is
      procedure Run (T : in out Fixture);
   end Checks;
   package body Checks is
      package F is new Ricemath_Optim_Small.Generic_Floats (Real);
      package R is new Fixture_Replay (Real);
      package L is new Ricemath_Optim_Small.Generic_Linalg (Real, R.Types);
      package M is new Ricemath_Optim_Small.Generic_Lm (Real, R.Types, L);
      type Problem is (Rosen_Ls, Exp_Fit, Quad_Fit, Circle);
      Current  : Problem := Rosen_Ls;
      Outliers : Boolean := False;
      --  The data of the fixture problems, as in the generator mirror.
      Exp_Y    : constant array (0 .. 7) of Long_Float :=
        [2.05, 1.18, 0.75, 0.43, 0.29, 0.15, 0.10, 0.06];
      Quad_Y   : constant array (0 .. 5) of Long_Float :=
        [1.1, 1.9, 3.2, 4.8, 7.1, 9.9];
      Px       : constant array (0 .. 5) of Long_Float :=
        [4.0, 3.1, 1.0, -1.9, -2.1, 1.2];
      Py       : constant array (0 .. 5) of Long_Float :=
        [2.1, 4.2, 5.0, 2.9, 0.8, -1.0];
      function Rows_Of (P : Problem) return Natural
      is (case P is
            when Rosen_Ls          => 2,
            when Exp_Fit           => 8,
            when Quad_Fit | Circle => 6);
      procedure Res (X : L.Vector; Rv : out L.Vector);
      procedure Res (X : L.Vector; Rv : out L.Vector) is
      begin
         for K in Rv'Range loop
            declare
               T : constant Real := Real (K);
            begin
               case Current is
                  when Rosen_Ls =>
                     Rv (0) := 10.0 * (X (1) - X (0) * X (0));
                     Rv (1) := 1.0 - X (0);

                  when Exp_Fit  =>
                     Rv (K) := X (0) * F.Exp (X (1) * T) - Real (Exp_Y (K));

                  when Quad_Fit =>
                     Rv (K) :=
                       X (0) + T * (X (1) + T * X (2)) - Real (Quad_Y (K));

                  when Circle   =>
                     declare
                        Dx : constant Real := Real (Px (K)) - X (0);
                        Dy : constant Real := Real (Py (K)) - X (1);
                     begin
                        Rv (K) := F.Sqrt (Dx * Dx + Dy * Dy) - X (2);
                     end;
               end case;
            end;
         end loop;
         if Outliers then
            Rv (1) := Rv (1) - 2.0;
            Rv (Rv'Last - 1) := Rv (Rv'Last - 1) + 2.0;
         end if;
      end Res;
      procedure Jac (X : L.Vector; J : out L.Vector);
      procedure Jac (X : L.Vector; J : out L.Vector) is
         N : constant Natural := X'Length;
      begin
         if Current = Rosen_Ls then
            J (0 .. 3) := [-20.0 * X (0), 10.0, -1.0, 0.0];
            return;
         end if;
         for K in 0 .. Rows_Of (Current) - 1 loop
            declare
               T : constant Real := Real (K);
               E : constant Real := F.Exp (X (1) * T);
            begin
               case Current is
                  when Exp_Fit  =>
                     J (K * N .. K * N + 1) := [E, X (0) * T * E];

                  when Quad_Fit =>
                     J (K * N .. K * N + 2) := [1.0, T, T * T];

                  when others   =>
                     declare
                        Dx : constant Real := Real (Px (K)) - X (0);
                        Dy : constant Real := Real (Py (K)) - X (1);
                        D  : constant Real := F.Sqrt (Dx * Dx + Dy * Dy);
                     begin
                        J (K * N .. K * N + 2) := [-Dx / D, -Dy / D, -1.0];
                     end;
               end case;
            end;
         end loop;
      end Jac;
      function List (Text : String) return L.Vector;
      function List (Text : String) return L.Vector is
         V     : L.Vector (0 .. 2);
         N     : Natural := 0;
         First : Positive := Text'First;
      begin
         for I in Text'First .. Text'Last + 1 loop
            if I > Text'Last or else Text (I) = ',' then
               V (N) := Real (Number (Text (First .. I - 1)));
               N := N + 1;
               First := I + 1;
            end if;
         end loop;
         return V (0 .. N - 1);
      end List;
      function Run_Row (C : Row) return R.Outcome;
      function Run_Row (C : Row) return R.Outcome is
         Variant : constant String := Field (C, 3);
         Start   : constant L.Vector := List (Field (C, X0));
         X       : L.Vector :=
           Start (0 .. (if Variant = "empty_x" then -1 else Start'Last));
         Mm      : constant Natural := Natural'Value (Field (C, 10));
         O       : R.Types.Options_Type := R.Types.Default_Options;
         Lost    : constant Natural :=
           (if Variant = "short_work" then 1 else 0);
         W       :
           constant L.Vector
                      (0 .. Natural (M.Work_Len (Mm, X'Length)) - 1 - Lost) :=
             [others => 0.0];
      begin
         Current := Problem'Value (Field (C, 2));
         if Field (C, 7) /= "-" then
            O.Xtol_Abs := Real (Number (C, 7));
            O.Xtol_Rel := O.Xtol_Abs;
         end if;
         if Field (C, 8) /= "-" then
            O.Ftol_Abs := Real (Number (C, 8));
            O.Ftol_Rel := O.Ftol_Abs;
         end if;
         if Field (C, 9) /= "-" then
            O.Max_Evals := Count'Value (Field (C, 9));
         end if;
         declare
            Fit : constant M.Fit_Result :=
              (if Field (C, Func) = "levenberg_marquardt_fd"
               then M.Levenberg_Marquardt_FD (Res'Access, X, Mm, O, W)
               else
                 M.Levenberg_Marquardt (Res'Access, Jac'Access, X, Mm, O, W));
            Got : R.Outcome (X'Length + 1);
         begin
            Got.Has_Error := not Fit.Ok;
            if Fit.Ok then
               for I in X'Range loop
                  Got.Values (I + 1) := X (I);
               end loop;
               Got.Values (X'Length + 1) := Fit.Item.Value;
               Got.Has_Evals := True;
               Got.Evals := Fit.Item.Evaluations;
            else
               Got.Error := Fit.Error;
            end if;
            return Got;
         end;
      end Run_Row;
      --  Column N (from 1) of a tab-separated line.
      function Col (Line : String; N : Positive) return String;
      function Col (Line : String; N : Positive) return String is
         First : Positive := Line'First;
         Seen  : Positive := 1;
      begin
         for I in Line'Range loop
            if Line (I) = ASCII.HT then
               if Seen = N then
                  return Line (First .. I - 1);
               end if;
               Seen := Seen + 1;
               First := I + 1;
            end if;
         end loop;
         return Line (First .. Line'Last);
      end Col;
      function Loss_Of (Name : String) return Loss_Kind
      is (if Name = "linear"
          then Linear
          elsif Name = "soft_l1"
          then Soft_L1
          elsif Name = "huber"
          then Huber
          elsif Name = "cauchy"
          then Cauchy
          else Arctan);
      --  Robust replay: reference rows of tests/data/lm_robust.
      procedure Robust_Row (Line : String; Errors : in out Natural);
      procedure Robust_Row (Line : String; Errors : in out Natural) is
         Prob  : constant Problem := Problem'Value (Col (Line, 3));
         Start : constant L.Vector :=
           (case Prob is
              when Exp_Fit  => [1.0, -0.1],
              when Quad_Fit => [1.0, 0.5, 0.25],
              when others   => [0.0, 0.0, 1.0]);
         X     : L.Vector := Start;
         Mr    : constant Natural := Rows_Of (Prob);
         W     :
           constant L.Vector
                      (0 .. Natural (M.Robust_Work_Len (Mr, X'Length)) - 1) :=
             [others => 0.0];
         O     : R.Types.Options_Type := R.Types.Default_Options;
         Tol   : constant Real :=
           (if Real'Machine_Mantissa = 24 then 1.0E-4 else 1.0E-9);
         Loss  : constant Loss_Kind := Loss_Of (Col (Line, 2));
         Fit   : M.Fit_Result;
      begin
         Current := Prob;
         Outliers := Col (Line, 4) = "2";
         O.Xtol_Rel := Tol;
         O.Xtol_Abs := Tol;
         O.Ftol_Rel := Tol;
         Fit :=
           M.Levenberg_Marquardt_Robust
             (Res'Access,
              Jac'Access,
              Loss,
              Real (Number (Col (Line, 5))),
              X,
              Mr,
              O,
              W);
         if Col (Line, 12) /= "-" then
            pragma Assert (not Fit.Ok and then Fit.Error.Kind = Invalid_Input);
            pragma Assert (L."=" (X, Start));
            Errors := Errors + 1;
            return;
         end if;
         pragma Assert (Fit.Ok);
         declare
            I     : constant Natural := Natural'Value (Col (Line, 6));
            Got   : constant Real :=
              (if I = X'Length then Fit.Item.Value else X (I));
            Bound : constant Real :=
              Real (Number (Col (Line, 8)) * Number (Col (Line, 9)));
            Ev    : constant Long_Float := Number (Col (Line, 11));
         begin
            pragma Assert (abs (Got - Real (Number (Col (Line, 7)))) <= Bound);
            pragma
              Assert
                (Long_Float (Fit.Item.Evaluations)
                   <= Long_Float'Max (2.0 * Ev, Ev + 30.0));
         end;
      end Robust_Row;
      procedure Robust_Replay;
      procedure Robust_Replay is
         File         : Ada.Text_IO.File_Type;
         Rows, Errors : Natural := 0;
         Header       : Boolean := True;
      begin
         Ada.Text_IO.Open
           (File,
            Ada.Text_IO.In_File,
            "tests/data/lm_robust"
            & (if Real'Machine_Mantissa = 24 then "_f32.tsv" else ".tsv"));
         while not Ada.Text_IO.End_Of_File (File) loop
            declare
               Line : constant String := Ada.Text_IO.Get_Line (File);
            begin
               if Line'Length > 0 and then Line (Line'First) /= '#' then
                  if Header then
                     Header := False;
                  else
                     Robust_Row (Line, Errors);
                     Rows := Rows + 1;
                  end if;
               end if;
            end;
         end loop;
         Ada.Text_IO.Close (File);
         Outliers := False;
         pragma Assert (Rows = 184 and then Errors = 4);
      end Robust_Replay;
      procedure Replay;
      procedure Replay is
         Rows, Errors : Natural := 0;
      begin
         for C of
           Read
             ("tests/fixtures/cases"
              & (if Real'Machine_Mantissa = 24 then "_f32.tsv" else ".tsv"))
         loop
            if Field (C, Func)
               in "levenberg_marquardt" | "levenberg_marquardt_fd"
            then
               declare
                  Got : constant R.Outcome := Run_Row (C);
               begin
                  Rows := Rows + 1;
                  Errors := Errors + (if Got.Has_Error then 1 else 0);
                  R.Check (C, Got);
               end;
            end if;
         end loop;
         pragma Assert (Rows = 40 and then Errors = 12);
      end Replay;
      --  Port: Rosenbrock least squares reaches (1, 1), the cost falls.
      procedure Rosen (Use_Fd : Boolean);
      procedure Rosen (Use_Fd : Boolean) is
         X   : L.Vector := [-1.2, 1.0];
         W   : constant L.Vector (0 .. 45) := [others => 0.0];
         O   : constant R.Types.Options_Type := R.Types.Default_Options;
         Tol : constant Real :=
           (if Real'Machine_Mantissa = 24 then 1.0E-3 else 1.0E-7);
         Fit : constant M.Fit_Result :=
           (if Use_Fd
            then M.Levenberg_Marquardt_FD (Res'Access, X, 2, O, W)
            else M.Levenberg_Marquardt (Res'Access, Jac'Access, X, 2, O, W));
      begin
         pragma
           Assert
             (Fit.Ok
                and then abs (X (0) - 1.0) <= Tol
                and then abs (X (1) - 1.0) <= Tol
                and then Fit.Item.Value <= 12.1);
      end Rosen;
      procedure Run (T : in out Fixture) is
         pragma Unreferenced (T);
         E : L.Vector := [0.0];
         W : constant L.Vector (0 .. 9) := [others => 0.0];
         S : M.Fit_Result;
      begin
         Replay;
         Robust_Replay;
         Current := Rosen_Ls;
         pragma Assert (M.Work_Len (8, 2) = 46);
         Rosen (False);
         Rosen (True);
         S :=
           M.Levenberg_Marquardt_FD
             (Res'Access, E, 0, R.Types.Default_Options, W);
         pragma Assert (not S.Ok and then S.Error.Kind = Invalid_Input);
         E := [F.NaN];
         S :=
           M.Levenberg_Marquardt_FD
             (Res'Access, E, 1, R.Types.Default_Options, W);
         pragma
           Assert
             (not S.Ok
                and then R.Types.Message (S.Error)
                         = "invalid input x: must be nonempty and finite");
      end Run;
   end Checks;
   package Float_Check is new Checks (Float);
   package Long_Check is new Checks (Long_Float);
   procedure Float_Lm (T : in out Fixture) renames Float_Check.Run;
   procedure Long_Lm (T : in out Fixture) renames Long_Check.Run;
end Check_Lm;
