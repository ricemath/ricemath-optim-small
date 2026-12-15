with Ada.Text_IO;
with Fixture_Tables;
with Fixture_Replay;
with Ricemath_Optim_Small;
with Ricemath_Optim_Small.Generic_Floats;
with Ricemath_Optim_Small.Generic_Powell;

package body Check_Powell is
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
      package M is new Ricemath_Optim_Small.Generic_Powell (Real, R.Types);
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
            Fit : constant M.Fit_Result := M.Powell (Obj'Access, X, O, W);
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
            if Field (C, Func) = "powell" then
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
      --  Port: Booth from the origin reaches (1, 3).
      procedure Booth_From_Origin;
      procedure Booth_From_Origin is
         X   : M.Vector := [0.0, 0.0];
         W   : constant M.Vector (0 .. 9) := [others => 0.0];
         Tol : constant Real :=
           (if Real'Machine_Mantissa = 24 then 1.0E-2 else 1.0E-6);
         Fit : M.Fit_Result;
      begin
         Current := Booth;
         Fit := M.Powell (Obj'Access, X, Fresh, W);
         pragma
           Assert
             (Fit.Ok
                and then abs (X (0) - 1.0) < Tol
                and then abs (X (1) - 3.0) < Tol);
      end Booth_From_Origin;
      --  Port: the value is never above the value at the start.
      procedure Value_Not_Above_Start;
      procedure Value_Not_Above_Start is
         W   : constant M.Vector (0 .. 27) := [others => 0.0];
         Fit : M.Fit_Result;
      begin
         for S in Shape loop
            if S in Sphere3 | Beale | Ellipse4 | Far2 then
               declare
                  N     : constant Natural :=
                    (case S is
                       when Sphere3  => 3,
                       when Ellipse4 => 4,
                       when others   => 2);
                  X     : M.Vector (0 .. N - 1) :=
                    (if S in Sphere3 | Ellipse4
                     then [others => 0.0]
                     else [others => 1.0]);
                  Start : Real;
               begin
                  Current := S;
                  Start := Obj (X);
                  Fit := M.Powell (Obj'Access, X, Fresh, W);
                  pragma Assert (Fit.Ok and then Fit.Item.Value <= Start);
               end;
            end if;
         end loop;
      end Value_Not_Above_Start;
      --  Port: max_evals = 12 stops with Iteration_Limit, x is finite.
      procedure Limit_Keeps_Best;
      procedure Limit_Keeps_Best is
         X   : M.Vector := [-1.2, 1.0];
         W   : constant M.Vector (0 .. 9) := [others => 0.0];
         O   : R.Types.Options_Type := Fresh;
         Fit : M.Fit_Result;
      begin
         Current := Rosenbrock;
         O.Max_Evals := 12;
         Fit := M.Powell (Obj'Access, X, O, W);
         pragma
           Assert
             (not Fit.Ok
                and then Fit.Error.Kind = Iteration_Limit
                and then F.Is_Nan (Fit.Error.X)
                and then F.Is_Finite (X (0))
                and then F.Is_Finite (X (1)));
      end Limit_Keeps_Best;
      --  A start value that is not finite stops after one call.
      procedure Start_Not_Finite;
      procedure Start_Not_Finite is
         W   : constant M.Vector (0 .. 3) := [others => 0.0];
         Fit : M.Fit_Result;
      begin
         for S in Raw_Nan .. Raw_Neg_Inf loop
            declare
               X : M.Vector := [1.0];
            begin
               Current := S;
               Calls := 0;
               Fit := M.Powell (Obj'Access, X, Fresh, W);
               pragma
                 Assert
                   (not Fit.Ok
                      and then Fit.Error.Kind = Non_Finite_Value
                      and then Fit.Error.NF_Evaluations = 1
                      and then Calls = 1
                      and then X (0) = 1.0);
            end;
         end loop;
      end Start_Not_Finite;
      --  Checks run in the order x, options, work; the bounded form checks
      --  lower, upper, their order and x inside the box first.
      procedure Validation_Order;
      procedure Validation_Order is
         W   : constant M.Vector (0 .. 9) := [others => 0.0];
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
         Fit := M.Powell (Obj'Access, X, Bad, W (0 .. 2));
         pragma Assert (Name (Fit) = "ftol_abs");
         Fit := M.Powell (Obj'Access, X, Fresh, W (0 .. 2));
         pragma Assert (Name (Fit) = "work");
         Fit := M.Powell (Obj'Access, X (0 .. -1), Fresh, W);
         pragma Assert (Name (Fit) = "x");
         X := [F.NaN, 2.0];
         Fit := M.Powell (Obj'Access, X, Bad, W);
         pragma Assert (Name (Fit) = "x");
         X := [1.0, 2.0];
         Fit := M.Powell_Bounded (Obj'Access, X, [0.0], [3.0, 3.0], Fresh, W);
         pragma Assert (Name (Fit) = "lower");
         Fit :=
           M.Powell_Bounded
             (Obj'Access, X, [0.0, 0.0], [3.0, F.Infinity], Fresh, W);
         pragma Assert (Name (Fit) = "upper");
         Fit :=
           M.Powell_Bounded (Obj'Access, X, [0.0, 4.0], [3.0, 3.0], Fresh, W);
         pragma
           Assert
             (Name (Fit) = "lower"
                and then R.Types.Message (Fit.Error)
                         = "invalid input lower: must not exceed upper");
         Fit :=
           M.Powell_Bounded (Obj'Access, X, [1.5, 0.0], [3.0, 3.0], Fresh, W);
         pragma Assert (Name (Fit) = "x");
         Fit :=
           M.Powell_Bounded (Obj'Access, X, [0.0, 0.0], [3.0, 3.0], Bad, W);
         pragma Assert (Name (Fit) = "ftol_abs");
      end Validation_Order;
      --  Bounded: a box that never binds gives the same result as no box;
      --  a fixed box never moves the point.
      procedure Boxes;
      procedure Boxes is
         A     : M.Vector := [0.0, 0.0, 0.0];
         B     : M.Vector := [0.0, 0.0, 0.0];
         W     : constant M.Vector (0 .. 17) := [others => 0.0];
         Big   : constant Real := Real'Last;
         Plain : M.Fit_Result;
         Boxed : M.Fit_Result;
         Fixed : M.Vector := [1.0];
      begin
         Current := Sphere3;
         Plain := M.Powell (Obj'Access, A, Fresh, W);
         Boxed :=
           M.Powell_Bounded
             (Obj'Access, B, [-Big, -Big, -Big], [Big, Big, Big], Fresh, W);
         Ada.Text_IO.Put_Line
           (Boolean'Image (Plain.Ok)
            & Boolean'Image (Boxed.Ok)
            & Real'Image (A (0))
            & Real'Image (B (0))
            & Real'Image (A (1))
            & Real'Image (B (1)));
         pragma
           Assert
             (Plain.Ok
                and then Boxed.Ok
                and then (for all I in A'Range =>
                            abs (A (I) - B (I)) < 1.0E-3));
         Current := Fixed_Box;
         Escaped := False;
         Plain := M.Powell_Bounded (Obj'Access, Fixed, [1.0], [1.0], Fresh, W);
         pragma
           Assert (Plain.Ok and then not Escaped and then Fixed (0) = 1.0);
      end Boxes;
      procedure Run (T : in out Fixture) is
         pragma Unreferenced (T);
      begin
         Replay;
         pragma Assert (M.Work_Len (0) = 0 and then M.Work_Len (1) = 4);
         pragma Assert (M.Work_Len (2) = 10 and then M.Work_Len (4) = 28);
         Booth_From_Origin;
         Value_Not_Above_Start;
         Limit_Keeps_Best;
         Start_Not_Finite;
         Validation_Order;
         Boxes;
      end Run;
   end Checks;
   package Float_Check is new Checks (Float);
   package Long_Check is new Checks (Long_Float);
   procedure Float_Powell (T : in out Fixture) renames Float_Check.Run;
   procedure Long_Powell (T : in out Fixture) renames Long_Check.Run;
end Check_Powell;
