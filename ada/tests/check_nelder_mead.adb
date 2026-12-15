with Ada.Text_IO;
with Fixture_Tables;
with Fixture_Replay;
with Ricemath_Optim_Small;
with Ricemath_Optim_Small.Generic_Floats;
with Ricemath_Optim_Small.Generic_Nelder_Mead;

package body Check_Nelder_Mead is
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
      package M is new
        Ricemath_Optim_Small.Generic_Nelder_Mead (Real, R.Types);
      type Shape is
        (Sphere3,
         Rosenbrock,
         Beale,
         Booth,
         Ellipse4,
         Far2,
         Offset2,
         Nan_Fn,
         Nan_Past_Three,
         Raw_Nan,
         Raw_Inf,
         Raw_Neg_Inf,
         Fixed_Box);
      use type M.Vector;
      use type R.Types.Minimum_Type;
      Current : Shape := Sphere3;
      Calls   : Natural := 0;
      Escaped : Boolean := False;
      Weights : constant array (0 .. 3) of Real := [1.0, 10.0, 100.0, 1000.0];
      Centers : constant array (0 .. 3) of Real := [1.0, -1.0, 2.0, 0.5];
      function Sq (V : Real) return Real
      is (V * V);
      --  The test problems of the generator mirror, same operation order.
      function Obj (X : M.Vector) return Real;
      function Obj (X : M.Vector) return Real is
         S : Real := 0.0;
      begin
         Calls := Calls + 1;
         case Current is
            when Sphere3        =>
               return Sq (X (0) - 1.0) + Sq (X (1) + 2.0) + Sq (X (2) - 0.5);

            when Rosenbrock     =>
               return 100.0 * Sq (X (1) - X (0) * X (0)) + Sq (1.0 - X (0));

            when Beale          =>
               declare
                  Y : constant Real := X (1);
                  A : constant Real := 1.5 - X (0) + X (0) * Y;
                  B : constant Real := 2.25 - X (0) + X (0) * (Y * Y);
                  D : constant Real := 2.625 - X (0) + X (0) * (Y * Y * Y);
               begin
                  return Sq (A) + Sq (B) + Sq (D);
               end;

            when Booth          =>
               return
                 Sq (X (0) + 2.0 * X (1) - 7.0)
                 + Sq (2.0 * X (0) + X (1) - 5.0);

            when Ellipse4       =>
               for I in 0 .. 3 loop
                  S := S + Weights (I) * Sq (X (I) - Centers (I));
               end loop;
               return S;

            when Far2           =>
               return Sq (X (0) - 100.5) + 2.0 * Sq (X (1) + 50.25);

            when Offset2        =>
               return 100.0 + (Sq (X (0) - 0.5) + Sq (X (1) - 0.25));

            when Nan_Fn         =>
               return F.NaN;

            when Nan_Past_Three =>
               return (if X (0) > 3.0 then F.NaN else Sq (X (0)) + Sq (X (1)));

            when Raw_Nan        =>
               return F.NaN;

            when Raw_Inf        =>
               return F.Infinity;

            when Raw_Neg_Inf    =>
               return -F.Infinity;

            when Fixed_Box      =>
               Escaped := Escaped or else X (0) /= 1.0;
               return X (0) * X (0);
         end case;
      end Obj;
      function List (Text : String) return M.Vector;
      function List (Text : String) return M.Vector is
         V     : M.Vector (0 .. 5);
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
         Start   : constant M.Vector := List (Field (C, X0));
         X       : M.Vector :=
           Start (0 .. (if Variant = "empty_x" then -1 else Start'Last));
         O       : R.Types.Options_Type := R.Types.Default_Options;
         Lost    : constant Natural :=
           (if Variant = "short_work" then 1 else 0);
         Len     : constant Natural := Natural (M.Work_Len (X'Length));
         W       : constant M.Vector (0 .. Len - 1 - Lost) := [others => 0.0];
      begin
         Current := Shape'Value (Field (C, Problem));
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
            Fit : constant M.Fit_Result := M.Nelder_Mead (Obj'Access, X, O, W);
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
      procedure Replay;
      procedure Replay is
         Rows, Errors : Natural := 0;
      begin
         for C of
           Read
             ("tests/fixtures/cases"
              & (if Real'Machine_Mantissa = 24 then "_f32.tsv" else ".tsv"))
         loop
            if Field (C, Func) = "nelder_mead" then
               declare
                  Got : constant R.Outcome := Run_Row (C);
               begin
                  Rows := Rows + 1;
                  Errors := Errors + (if Got.Has_Error then 1 else 0);
                  R.Check (C, Got);
               end;
            end if;
         end loop;
         pragma
           Assert
             (Rows = (if Real'Machine_Mantissa = 24 then 30 else 54)
                and then Errors = 6);
      end Replay;
      function Fresh return R.Types.Options_Type
      is (R.Types.Default_Options);
      --  Port: Rosenbrock from (-1.2, 1) reaches (1, 1) and stops by
      --  tolerance; the value does not exceed the start value.
      procedure Standard_Start;
      procedure Standard_Start is
         X     : M.Vector := [-1.2, 1.0];
         W     : constant M.Vector (0 .. 14) := [others => 0.0];
         Tol   : constant Real :=
           (if Real'Machine_Mantissa = 24 then 2.0E-2 else 1.0E-6);
         Start : Real;
         Fit   : M.Fit_Result;
      begin
         Current := Rosenbrock;
         Start := Obj (X);
         Fit := M.Nelder_Mead (Obj'Access, X, Fresh, W);
         pragma
           Assert
             (Fit.Ok
                and then Fit.Item.Value <= Start
                and then Fit.Item.Stop = Tolerance
                and then abs (X (0) - 1.0) < Tol
                and then abs (X (1) - 1.0) < Tol);
      end Standard_Start;
      --  Port: a NaN value past x0 = 3 counts as +inf.
      procedure Nan_Counts_As_Inf;
      procedure Nan_Counts_As_Inf is
         X   : M.Vector := [2.9, 0.5];
         W   : constant M.Vector (0 .. 14) := [others => 0.0];
         Tol : constant Real :=
           (if Real'Machine_Mantissa = 24 then 2.0E-2 else 1.0E-5);
         Fit : M.Fit_Result;
      begin
         Current := Nan_Past_Three;
         Fit := M.Nelder_Mead (Obj'Access, X, Fresh, W);
         pragma
           Assert
             (Fit.Ok
                and then Fit.Item.Stop = Tolerance
                and then abs X (0) < Tol
                and then abs X (1) < Tol);
      end Nan_Counts_As_Inf;
      --  Port: the evaluation limit keeps the best vertex in x.
      procedure Limit_Keeps_Best;
      procedure Limit_Keeps_Best is
         X   : M.Vector := [-1.2, 1.0];
         W   : constant M.Vector (0 .. 14) := [others => 0.0];
         O   : R.Types.Options_Type := Fresh;
         Fit : M.Fit_Result;
      begin
         Current := Rosenbrock;
         O.Max_Evals := 12;
         Fit := M.Nelder_Mead (Obj'Access, X, O, W);
         pragma
           Assert
             (not Fit.Ok
                and then Fit.Error.Kind = Iteration_Limit
                and then F.Is_Nan (Fit.Error.X)
                and then F.Is_Finite (X (0))
                and then F.Is_Finite (X (1))
                and then Obj (X) = Fit.Error.Value);
      end Limit_Keeps_Best;
      --  Port: a start value that is not finite stops after one call and
      --  leaves x unchanged; a fixed box (lower = upper) never moves.
      procedure Start_And_Fixed_Box;
      procedure Start_And_Fixed_Box is
         W   : constant M.Vector (0 .. 6) := [others => 0.0];
         O   : R.Types.Options_Type := Fresh;
         Fit : M.Fit_Result;
      begin
         for S in Raw_Nan .. Raw_Neg_Inf loop
            declare
               X : M.Vector := [1.0];
            begin
               Current := S;
               Calls := 0;
               Fit := M.Nelder_Mead (Obj'Access, X, Fresh, W);
               pragma
                 Assert
                   (not Fit.Ok
                      and then Fit.Error.Kind = Non_Finite_Value
                      and then Fit.Error.NF_Evaluations = 1
                      and then Calls = 1
                      and then X (0) = 1.0);
            end;
         end loop;
         declare
            X : M.Vector := [1.0];
         begin
            Current := Fixed_Box;
            Calls := 0;
            Escaped := False;
            O.Max_Evals := 1;
            Fit := M.Nelder_Mead_Bounded (Obj'Access, X, [1.0], [1.0], O, W);
            pragma
              Assert
                (Fit.Ok
                   and then Fit.Item.Stop = Tolerance
                   and then Fit.Item.Iterations = 0
                   and then Fit.Item.Evaluations = 2
                   and then Calls = 2
                   and then not Escaped
                   and then Fit.Item.Value = 1.0);
         end;
      end Start_And_Fixed_Box;
      --  Port: checks run in the order x, options, work; the bounded form
      --  checks lower, upper, their order and x inside the box first.
      procedure Validation_Order;
      procedure Validation_Order is
         W   : constant M.Vector (0 .. 6) := [others => 0.0];
         Bad : R.Types.Options_Type := Fresh;
         X   : M.Vector := [1.0, 2.0];
         Fit : M.Fit_Result;
         function Name (Fit : M.Fit_Result) return String
         is (if Fit.Ok
             then "ok"
             else R.Types.Texts.To_String (Fit.Error.Name));
      begin
         Current := Sphere3;
         Bad.Ftol_Abs := -1.0;
         Fit := M.Nelder_Mead (Obj'Access, X, Bad, W (0 .. 2));
         pragma Assert (Name (Fit) = "ftol_abs");
         Fit := M.Nelder_Mead (Obj'Access, X, Fresh, W (0 .. 2));
         pragma Assert (Name (Fit) = "work");
         Fit := M.Nelder_Mead (Obj'Access, X (0 .. -1), Fresh, W);
         pragma Assert (Name (Fit) = "x");
         X := [F.NaN, 2.0];
         Fit := M.Nelder_Mead (Obj'Access, X, Bad, W);
         pragma Assert (Name (Fit) = "x");
         X := [1.0, 2.0];
         Fit :=
           M.Nelder_Mead_Bounded (Obj'Access, X, [0.0], [3.0, 3.0], Fresh, W);
         pragma Assert (Name (Fit) = "lower");
         Fit :=
           M.Nelder_Mead_Bounded
             (Obj'Access, X, [0.0, 0.0], [3.0, F.Infinity], Fresh, W);
         pragma Assert (Name (Fit) = "upper");
         Fit :=
           M.Nelder_Mead_Bounded
             (Obj'Access, X, [0.0, 4.0], [3.0, 3.0], Fresh, W);
         pragma
           Assert
             (Name (Fit) = "lower"
                and then R.Types.Message (Fit.Error)
                         = "invalid input lower: must not exceed upper");
         Fit :=
           M.Nelder_Mead_Bounded
             (Obj'Access, X, [1.5, 0.0], [3.0, 3.0], Fresh, W);
         pragma Assert (Name (Fit) = "x");
         Fit :=
           M.Nelder_Mead_Bounded
             (Obj'Access, X, [0.0, 0.0], [3.0, 3.0], Bad, W);
         pragma Assert (Name (Fit) = "ftol_abs");
      end Validation_Order;
      --  Port: a box that never binds gives the same result as no box.
      procedure Inactive_Box;
      procedure Inactive_Box is
         A     : M.Vector := [0.0, 0.0, 0.0];
         B     : M.Vector := [0.0, 0.0, 0.0];
         W     : constant M.Vector (0 .. 14) := [others => 0.0];
         Big   : constant Real := Real'Last;
         Plain : M.Fit_Result;
         Boxed : M.Fit_Result;
      begin
         Current := Sphere3;
         Plain := M.Nelder_Mead (Obj'Access, A, Fresh, W);
         Boxed :=
           M.Nelder_Mead_Bounded
             (Obj'Access, B, [-Big, -Big, -Big], [Big, Big, Big], Fresh, W);
         Ada.Text_IO.Put_Line
           (Boolean'Image (Plain.Ok)
            & Boolean'Image (Boxed.Ok)
            & Boolean'Image (A = B)
            & Boolean'Image (Plain.Item = Boxed.Item)
            & Long_Float'Image (Long_Float (Plain.Item.Value))
            & Long_Float'Image (Long_Float (Boxed.Item.Value))
            & Natural'Image (Natural (Plain.Item.Evaluations))
            & Natural'Image (Natural (Boxed.Item.Evaluations)));
         pragma
           Assert
             (Plain.Ok
                and then Boxed.Ok
                and then A = B
                and then Plain.Item = Boxed.Item);
      end Inactive_Box;
      procedure Run (T : in out Fixture) is
         pragma Unreferenced (T);
      begin
         Replay;
         pragma Assert (M.Work_Len (0) = 1 and then M.Work_Len (1) = 7);
         pragma Assert (M.Work_Len (2) = 15 and then M.Work_Len (4) = 37);
         Standard_Start;
         Nan_Counts_As_Inf;
         Limit_Keeps_Best;
         Start_And_Fixed_Box;
         Validation_Order;
         Inactive_Box;
      end Run;
   end Checks;
   package Float_Check is new Checks (Float);
   package Long_Check is new Checks (Long_Float);
   procedure Float_Nelder_Mead (T : in out Fixture) renames Float_Check.Run;
   procedure Long_Nelder_Mead (T : in out Fixture) renames Long_Check.Run;
end Check_Nelder_Mead;
