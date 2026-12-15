with Ricemath_Optim_Small.Generic_Floats;
with Ricemath_Optim_Small.Generic_Options;

package body Ricemath_Optim_Small.Generic_Nelder_Mead is
   package F is new Ricemath_Optim_Small.Generic_Floats (Real);
   package O is new Ricemath_Optim_Small.Generic_Options (Real, Types);
   C_Step : constant Long_Float := 0.05;

   function Work_Len (N : Natural) return Long_Long_Integer
   is (Long_Long_Integer (N + 1)
       * Long_Long_Integer (N)
       + Long_Long_Integer (N + 1)
       + 3 * Long_Long_Integer (N));

   function Bad (Name, Reason : String) return Fit_Result
   is (Ok => False, Error => Types.Invalid (Name, Reason));

   --  A value that is not finite counts as +inf.
   function Clean (V : Real) return Real
   is (if F.Is_Finite (V) then V else F.Infinity);

   function Finite (V : Vector) return Boolean
   is (for all E of V => F.Is_Finite (E));

   --  Vertices row by row, their values and the box (when Bounded).
   --  Cells is (n + 1) n. Lo and Hi hold one spare entry.
   type Simplex (N, Cells : Natural; Bounded : Boolean) is record
      V      : Vector (0 .. Cells);
      Fv     : Vector (0 .. N);
      Lo, Hi : Vector (0 .. N);
   end record;

   type Ranks is record
      Best, Worst, Second : Natural;
   end record;

   function Vertex (S : Simplex; I : Natural) return Vector;
   function Vertex (S : Simplex; I : Natural) return Vector is
      R : constant Vector (0 .. S.N - 1) :=
        S.V (I * S.N .. I * S.N + S.N - 1);
   begin
      return R;
   end Vertex;

   procedure Replace (S : in out Simplex; I : Natural; P : Vector; Fv : Real);
   procedure Replace (S : in out Simplex; I : Natural; P : Vector; Fv : Real)
   is
   begin
      S.V (I * S.N .. I * S.N + S.N - 1) := P;
      S.Fv (I) := Fv;
   end Replace;

   --  Clip to the box: max with the lower bound, then min with the upper.
   procedure Clip (S : Simplex; P : in out Vector);
   procedure Clip (S : Simplex; P : in out Vector) is
   begin
      if S.Bounded then
         for J in P'Range loop
            P (J) := F.Min (F.Max (P (J), S.Lo (J)), S.Hi (J));
         end loop;
      end if;
   end Clip;

   --  First index of the smallest value, last of the largest, and the first
   --  largest among the others.
   function Rank (S : Simplex) return Ranks;
   function Rank (S : Simplex) return Ranks is
      B : Natural := 0;
      W : Natural := 0;
      T : Natural;
   begin
      for I in S.Fv'Range loop
         if S.Fv (I) < S.Fv (B) then
            B := I;
         end if;
         if S.Fv (I) >= S.Fv (W) then
            W := I;
         end if;
      end loop;
      T := (if W = 0 then 1 else 0);
      for I in S.Fv'Range loop
         if I /= W and then S.Fv (I) > S.Fv (T) then
            T := I;
         end if;
      end loop;
      return (Best => B, Worst => W, Second => T);
   end Rank;

   --  Vertex 0 is x; vertex i moves x(i-1) by 0.05 max (abs, 1), inward
   --  when a box is set and the step passes the upper bound.
   procedure Initialize
     (S      : in out Simplex;
      Obj    : Objective_Access;
      X      : Vector;
      Failed : out Boolean);
   procedure Initialize
     (S      : in out Simplex;
      Obj    : Objective_Access;
      X      : Vector;
      Failed : out Boolean)
   is
      P : Vector (0 .. S.N - 1);
      D : Real;
   begin
      Failed := False;
      for I in 0 .. S.N loop
         P := X;
         if I > 0 then
            D := Real (C_Step) * F.Max (F.Absolute (P (I - 1)), F.One);
            if S.Bounded and then P (I - 1) + D > S.Hi (I - 1) then
               D := -D;
            end if;
            P (I - 1) := P (I - 1) + D;
         end if;
         Clip (S, P);
         declare
            Raw : constant Real := Obj (P);
         begin
            if I = 0 and then not F.Is_Finite (Raw) then
               Failed := True;
               return;
            end if;
            Replace (S, I, P, Clean (Raw));
         end;
      end loop;
   end Initialize;

   --  Trial point c + k (p - c), clipped to the box.
   function Along (S : Simplex; C, P : Vector; K : Real) return Vector;
   function Along (S : Simplex; C, P : Vector; K : Real) return Vector is
      R : Vector (0 .. S.N - 1);
   begin
      for J in R'Range loop
         R (J) := C (J) + K * (P (J) - C (J));
      end loop;
      Clip (S, R);
      return R;
   end Along;

   --  Shrink every vertex but the best toward the best.
   --  Returns the evaluations that it used.
   function Shrink
     (S : in out Simplex; Obj : Objective_Access; Best : Natural)
      return Count;
   function Shrink
     (S : in out Simplex; Obj : Objective_Access; Best : Natural)
      return Count
   is
      B    : constant Vector := Vertex (S, Best);
      Used : Count := 0;
   begin
      for I in S.Fv'Range loop
         if I /= Best then
            declare
               V : constant Vector := Along (S, B, Vertex (S, I), F.Half);
            begin
               Replace (S, I, V, Clean (Obj (V)));
               Used := Used + 1;
            end;
         end if;
      end loop;
      return Used;
   end Shrink;

   --  One step after the reflection: expansion, contraction or shrink.
   --  Returns the number of evaluations that it used.
   function Step
     (S    : in out Simplex;
      Obj  : Objective_Access;
      R    : Ranks;
      C, P : Vector;
      Fr   : Real) return Count;
   function Step
     (S    : in out Simplex;
      Obj  : Objective_Access;
      R    : Ranks;
      C, P : Vector;
      Fr   : Real) return Count
   is
      Worst : constant Vector := Vertex (S, R.Worst);
   begin
      if Fr < S.Fv (R.Best) then
         declare
            T  : constant Vector := Along (S, C, Worst, -F.Two);
            Fe : constant Real := Clean (Obj (T));
         begin
            if Fe < Fr then
               Replace (S, R.Worst, T, Fe);
            else
               Replace (S, R.Worst, P, Fr);
            end if;
            return 1;
         end;
      elsif Fr < S.Fv (R.Second) then
         Replace (S, R.Worst, P, Fr);
         return 0;
      end if;
      declare
         Outside : constant Boolean := Fr < S.Fv (R.Worst);
         T       : constant Vector :=
           Along (S, C, (if Outside then P else Worst), F.Half);
         Fc      : constant Real := Clean (Obj (T));
      begin
         if (Outside and then Fc <= Fr)
           or else (not Outside and then Fc < S.Fv (R.Worst))
         then
            Replace (S, R.Worst, T, Fc);
            return 1;
         end if;
         return 1 + Shrink (S, Obj, R.Best);
      end;
   end Step;

   --  Centroid of the vertices except the worst, rising index.
   function Centroid (S : Simplex; Worst : Natural) return Vector;
   function Centroid (S : Simplex; Worst : Natural) return Vector is
      C : Vector (0 .. S.N - 1) := [others => F.Zero];
   begin
      for I in S.Fv'Range loop
         if I /= Worst then
            for J in C'Range loop
               C (J) := C (J) + S.V (I * S.N + J);
            end loop;
         end if;
      end loop;
      for E of C loop
         E := E / F.From_Len (Long_Long_Integer (S.N));
      end loop;
      return C;
   end Centroid;

   function Converged
     (S : Simplex; R : Ranks; Options : Types.Options_Type) return Boolean;
   function Converged
     (S : Simplex; R : Ranks; Options : Types.Options_Type) return Boolean
   is
      Best  : constant Vector := Vertex (S, R.Best);
      Scale : Real := F.Zero;
      Size  : Real := F.Zero;
      Fb    : constant Real := S.Fv (R.Best);
   begin
      for E of Best loop
         Scale := F.Max (Scale, F.Absolute (E));
      end loop;
      for I in S.Fv'Range loop
         for J in Best'Range loop
            Size := F.Max (Size, F.Absolute (S.V (I * S.N + J) - Best (J)));
         end loop;
      end loop;
      return
        Size <= Options.Xtol_Abs + Options.Xtol_Rel * F.Absolute (Scale)
        and then S.Fv (R.Worst) - Fb
                 <= Options.Ftol_Abs + Options.Ftol_Rel * F.Absolute (Fb);
   end Converged;

   --  One iteration: reflect the worst vertex, then Step. Returns the
   --  evaluations that it used.
   function Iterate
     (S : in out Simplex; Obj : Objective_Access; R : Ranks) return Count;
   function Iterate
     (S : in out Simplex; Obj : Objective_Access; R : Ranks) return Count
   is
      C  : constant Vector := Centroid (S, R.Worst);
      W  : constant Vector := Vertex (S, R.Worst);
      P  : Vector (0 .. S.N - 1);
      Fr : Real;
   begin
      for J in P'Range loop
         P (J) := C (J) + (C (J) - W (J));
      end loop;
      Clip (S, P);
      Fr := Clean (Obj (P));
      return 1 + Step (S, Obj, R, C, P, Fr);
   end Iterate;

   --  The loop of both public functions. Box selects the clipped form.
   function Run
     (S       : in out Simplex;
      Obj     : Objective_Access;
      X       : in out Vector;
      Options : Types.Options_Type) return Fit_Result;
   function Run
     (S       : in out Simplex;
      Obj     : Objective_Access;
      X       : in out Vector;
      Options : Types.Options_Type) return Fit_Result
   is
      Iters : Count := 0;
      Evals : Count := Count (S.N + 1);
   begin
      loop
         declare
            R    : constant Ranks := Rank (S);
            Done : constant Boolean := Converged (S, R, Options);
         begin
            if Done
              or else Iters >= Options.Max_Iter
              or else Evals >= Options.Max_Evals
            then
               X := Vertex (S, R.Best);
               if Done then
                  return
                    (Ok   => True,
                     Item =>
                       (Value       => S.Fv (R.Best),
                        Iterations  => Iters,
                        Evaluations => Evals,
                        Jacobians   => 0,
                        Stop        => Tolerance));
               end if;
               return
                 (Ok    => False,
                  Error =>
                    (Kind           => Iteration_Limit,
                     X              => F.NaN,
                     Value          => S.Fv (R.Best),
                     IL_Iterations  => Iters,
                     IL_Evaluations => Evals));
            end if;
            Iters := Iters + 1;
            Evals := Evals + Iterate (S, Obj, R);
         end;
      end loop;
   end Run;

   function Minimize
     (Obj     : Objective_Access;
      X       : in out Vector;
      Options : Types.Options_Type;
      Work    : Vector;
      Box     : Boolean;
      Lower   : Vector;
      Upper   : Vector) return Fit_Result;
   function Minimize
     (Obj     : Objective_Access;
      X       : in out Vector;
      Options : Types.Options_Type;
      Work    : Vector;
      Box     : Boolean;
      Lower   : Vector;
      Upper   : Vector) return Fit_Result
   is
      N      : constant Natural := X'Length;
      Valid  : Types.Result;
      Failed : Boolean;
   begin
      if N = 0 or else not Finite (X) then
         return Bad ("x", "must be nonempty and finite");
      end if;
      Valid := O.Validate (Options);
      if not Valid.Ok then
         return (Ok => False, Error => Valid.Error);
      elsif Long_Long_Integer (Work'Length) < Work_Len (N) then
         return Bad ("work", "must hold the simplex and trial points");
      end if;
      declare
         S : Simplex (N, (N + 1) * N, Box);
      begin
         if Box then
            S.Lo (0 .. N - 1) := Lower;
            S.Hi (0 .. N - 1) := Upper;
         end if;
         Initialize (S, Obj, X, Failed);
         if Failed then
            return
              (Ok    => False,
               Error => (Kind => Non_Finite_Value, NF_Evaluations => 1));
         end if;
         return Run (S, Obj, X, Options);
      end;
   end Minimize;

   function Nelder_Mead
     (Objective : Objective_Access;
      X         : in out Vector;
      Options   : Types.Options_Type;
      Work      : Vector) return Fit_Result
   is
      None : constant Vector (0 .. -1) := [];
   begin
      return Minimize (Objective, X, Options, Work, False, None, None);
   end Nelder_Mead;

   function Nelder_Mead_Bounded
     (Objective    : Objective_Access;
      X            : in out Vector;
      Lower, Upper : Vector;
      Options      : Types.Options_Type;
      Work         : Vector) return Fit_Result is
   begin
      if Lower'Length /= X'Length or else not Finite (Lower) then
         return Bad ("lower", "must match x and be finite");
      elsif Upper'Length /= X'Length or else not Finite (Upper) then
         return Bad ("upper", "must match x and be finite");
      end if;
      for I in X'Range loop
         if Lower (I) > Upper (I) then
            return Bad ("lower", "must not exceed upper");
         elsif X (I) < Lower (I) or else X (I) > Upper (I) then
            return Bad ("x", "must lie inside bounds");
         end if;
      end loop;
      return Minimize (Objective, X, Options, Work, True, Lower, Upper);
   end Nelder_Mead_Bounded;
end Ricemath_Optim_Small.Generic_Nelder_Mead;
