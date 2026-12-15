with Ricemath_Optim_Small.Generic_Bracket;
with Ricemath_Optim_Small.Generic_Brent;
with Ricemath_Optim_Small.Generic_Floats;
with Ricemath_Optim_Small.Generic_Options;

package body Ricemath_Optim_Small.Generic_Powell is
   package F is new Ricemath_Optim_Small.Generic_Floats (Real);
   package O is new Ricemath_Optim_Small.Generic_Options (Real, Types);
   package Br is new Ricemath_Optim_Small.Generic_Bracket (Real, Types);
   package Bt is new Ricemath_Optim_Small.Generic_Brent (Real, Types);

   function Work_Len (N : Natural) return Long_Long_Integer
   is (Long_Long_Integer (N)
       * Long_Long_Integer (N)
       + 3 * Long_Long_Integer (N));

   function Bad (Name, Reason : String) return Fit_Result
   is (Ok => False, Error => Types.Invalid (Name, Reason));

   function Finite (V : Vector) return Boolean
   is (for all E of V => F.Is_Finite (E));

   --  A sum of counts that stops at the largest count.
   function Add (A, B : Count) return Count
   is (if Count'Last - A < B then Count'Last else A + B);

   --  The state of one search. Dirs holds the directions row by row.
   --  Last = N - 1 and Cells = N N - 1 (a discriminant stands alone in a
   --  constraint).
   --  A search record cannot hold a null-free access before it is set.
   type Maybe_Access is access function (X : Vector) return Real;

   type Search
     (N, Last, Cells : Natural;
      Bounded        : Boolean)
   is record
      Obj       : Maybe_Access;
      X, Xs     : Vector (0 .. Last);
      D, Trial  : Vector (0 .. Last);
      Lo, Hi    : Vector (0 .. Last);
      Dirs      : Vector (0 .. Cells);
      Fx        : Real;
      Iters     : Count;
      Evals     : Count;
      Line_Opts : Types.Options_Type;
   end record;

   --  Clip to the box: max with the lower bound, then min with the upper.
   procedure Clip (Bounded : Boolean; Lo, Hi : Vector; P : in out Vector);
   procedure Clip (Bounded : Boolean; Lo, Hi : Vector; P : in out Vector) is
   begin
      if Bounded then
         for J in P'Range loop
            P (J) := F.Min (F.Max (P (J), Lo (J)), Hi (J));
         end loop;
      end if;
   end Clip;

   function Row (S : Search; I : Natural) return Vector;
   function Row (S : Search; I : Natural) return Vector is
      R : constant Vector (0 .. S.N - 1) :=
        S.Dirs (I * S.N .. I * S.N + S.N - 1);
   begin
      return R;
   end Row;

   function Limit (S : Search) return Fit_Result
   is (Ok    => False,
       Error =>
         (Kind           => Iteration_Limit,
          X              => F.NaN,
          Value          => S.Fx,
          IL_Iterations  => S.Iters,
          IL_Evaluations => S.Evals));

   --  The part of the line x + a u that lies inside the box. Nonzero is
   --  false when u is zero.
   procedure Interval
     (S : Search; U : Vector; Amin, Amax : out Real; Nonzero : out Boolean);
   procedure Interval
     (S : Search; U : Vector; Amin, Amax : out Real; Nonzero : out Boolean)
   is
      A, B : Real;
   begin
      Amin := -F.Max_Value;
      Amax := F.Max_Value;
      Nonzero := False;
      for J in U'Range loop
         if F.Absolute (U (J)) > F.Zero then
            Nonzero := True;
            A := (S.Lo (J) - S.X (J)) / U (J);
            B := (S.Hi (J) - S.X (J)) / U (J);
            Amin := F.Max (Amin, F.Min (A, B));
            Amax := F.Min (Amax, F.Max (A, B));
         end if;
      end loop;
   end Interval;

   --  One line search along U from x. Ok is false after a failed search.
   --  Moves x and fx only when the line minimum is below fx.
   procedure Line (S : in out Search; U : Vector; Ok : out Boolean);
   procedure Line (S : in out Search; U : Vector; Ok : out Boolean) is
      function G (Alpha : Real) return Real;
      function G (Alpha : Real) return Real is
      begin
         for J in U'Range loop
            S.Trial (J) := S.X (J) + Alpha * U (J);
         end loop;
         Clip (S.Bounded, S.Lo, S.Hi, S.Trial);
         return S.Obj.all (S.Trial);
      end G;
      A, B    : Real;
      Used    : Count := 0;
      Nonzero : Boolean;
      Bracket : Br.Bracket_Result;
      Found   : Bt.Scalar_Result;
   begin
      Ok := True;
      if S.Bounded then
         Interval (S, U, A, B, Nonzero);
         if A >= B or else not Nonzero then
            return;
         end if;
      else
         Bracket := Br.Bracket_Min (G'Access, F.Zero, F.One, S.Line_Opts);
         if not Bracket.Ok then
            Ok := False;
            return;
         end if;
         A := Bracket.Item.A;
         B := Bracket.Item.C;
         Used := Bracket.Item.Evaluations;
      end if;
      Found := Bt.Brent_Min (G'Access, A, B, S.Line_Opts);
      if not Found.Ok then
         Ok := False;
         return;
      end if;
      if Found.Item.Value < S.Fx then
         for J in U'Range loop
            S.X (J) := S.X (J) + Found.Item.X * U (J);
         end loop;
         Clip (S.Bounded, S.Lo, S.Hi, S.X);
         S.Fx := Found.Item.Value;
      end if;
      S.Evals := Add (S.Evals, Used + Found.Item.Evaluations);
   end Line;

   --  Row ib takes the last row, then the last row takes D.
   procedure Replace_Row (S : in out Search; Ib : Natural);
   procedure Replace_Row (S : in out Search; Ib : Natural) is
      Last : constant Natural := (S.N - 1) * S.N;
   begin
      S.Dirs (Ib * S.N .. Ib * S.N + S.N - 1) :=
        S.Dirs (Last .. Last + S.N - 1);
      S.Dirs (Last .. Last + S.N - 1) := S.D;
   end Replace_Row;

   --  The trial point x + d: line search along d when the extrapolation
   --  test accepts it. Ok is false after a failed search.
   procedure Extrapolate
     (S : in out Search; Fs, Big : Real; Ib : Natural; Ok : out Boolean);
   procedure Extrapolate
     (S : in out Search; Fs, Big : Real; Ib : Natural; Ok : out Boolean)
   is
      Ft, A, B, T : Real;
      Dir         : Vector (0 .. S.N - 1);
   begin
      Ok := True;
      for J in S.D'Range loop
         S.D (J) := S.X (J) - S.Xs (J);
      end loop;
      for J in S.D'Range loop
         S.Trial (J) := S.X (J) + S.D (J);
      end loop;
      Clip (S.Bounded, S.Lo, S.Hi, S.Trial);
      Ft := S.Obj.all (S.Trial);
      if not F.Is_Finite (Ft) then
         Ft := F.Infinity;
      end if;
      S.Evals := Add (S.Evals, 1);
      if Ft < Fs then
         A := Fs - S.Fx - Big;
         B := Fs - Ft;
         T := F.Two * (Fs - F.Two * S.Fx + Ft) * (A * A) - Big * (B * B);
         if T < F.Zero then
            Dir := S.D;
            Line (S, Dir, Ok);
            if Ok then
               Replace_Row (S, Ib);
            end if;
         end if;
      end if;
   end Extrapolate;

   --  One pass over the directions. Ok is false after a failed search.
   --  Big and Ib are the largest decrease and its direction.
   procedure Pass
     (S : in out Search; Big : out Real; Ib : out Natural; Ok : out Boolean);
   procedure Pass
     (S : in out Search; Big : out Real; Ib : out Natural; Ok : out Boolean)
   is
      Fp : Real;
   begin
      Big := F.Zero;
      Ib := 0;
      Ok := True;
      for I in 0 .. S.N - 1 loop
         Fp := S.Fx;
         Line (S, Row (S, I), Ok);
         if not Ok then
            return;
         end if;
         if Fp - S.Fx > Big then
            Big := Fp - S.Fx;
            Ib := I;
         end if;
      end loop;
   end Pass;

   --  The loop of both public functions.
   function Run
     (S : in out Search; X : in out Vector; Options : Types.Options_Type)
      return Fit_Result;
   function Run
     (S : in out Search; X : in out Vector; Options : Types.Options_Type)
      return Fit_Result
   is
      Fs, Big : Real;
      Ib      : Natural;
      Ok      : Boolean;
      Result  : Fit_Result;
   begin
      loop
         if S.Iters >= Options.Max_Iter or else S.Evals >= Options.Max_Evals
         then
            Result := Limit (S);
            exit;
         end if;
         S.Iters := S.Iters + 1;
         S.Xs := S.X;
         Fs := S.Fx;
         Pass (S, Big, Ib, Ok);
         if not Ok then
            Result := Limit (S);
            exit;
         end if;
         if F.Two * (Fs - S.Fx)
           <= Options.Ftol_Rel
              * (F.Absolute (Fs) + F.Absolute (S.Fx))
              + Options.Ftol_Abs
         then
            Result :=
              (Ok   => True,
               Item =>
                 (Value       => S.Fx,
                  Iterations  => S.Iters,
                  Evaluations => S.Evals,
                  Jacobians   => 0,
                  Stop        => Tolerance));
            exit;
         end if;
         Extrapolate (S, Fs, Big, Ib, Ok);
         if not Ok then
            Result := Limit (S);
            exit;
         end if;
      end loop;
      X := S.X;
      return Result;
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
      N     : constant Natural := X'Length;
      Valid : Types.Result;
   begin
      if N = 0 or else not Finite (X) then
         return Bad ("x", "must be nonempty and finite");
      end if;
      Valid := O.Validate (Options);
      if not Valid.Ok then
         return (Ok => False, Error => Valid.Error);
      elsif Long_Long_Integer (Work'Length) < Work_Len (N) then
         return Bad ("work", "must hold the directions and trial points");
      end if;
      declare
         S     : Search (N, N - 1, N * N - 1, Box);
         Start : Real;
      begin
         S.Obj := Maybe_Access (Obj);
         S.X := X;
         S.Xs := X;
         S.D := [others => F.Zero];
         S.Trial := [others => F.Zero];
         S.Lo := [others => F.Zero];
         S.Hi := [others => F.Zero];
         if Box then
            S.Lo := Lower;
            S.Hi := Upper;
         end if;
         S.Dirs := [others => F.Zero];
         for I in 0 .. N - 1 loop
            S.Dirs (I * N + I) := F.One;
         end loop;
         S.Iters := 0;
         S.Evals := 1;
         S.Line_Opts := Options;
         S.Line_Opts.Max_Iter := 100;
         S.Line_Opts.Max_Evals := 200;
         Start := Obj (S.X);
         if not F.Is_Finite (Start) then
            return
              (Ok    => False,
               Error => (Kind => Non_Finite_Value, NF_Evaluations => 1));
         end if;
         S.Fx := Start;
         return Run (S, X, Options);
      end;
   end Minimize;

   function Powell
     (Objective : Objective_Access;
      X         : in out Vector;
      Options   : Types.Options_Type;
      Work      : Vector) return Fit_Result
   is
      None : constant Vector (0 .. -1) := [];
   begin
      return Minimize (Objective, X, Options, Work, False, None, None);
   end Powell;

   function Powell_Bounded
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
         end if;
      end loop;
      for I in X'Range loop
         if X (I) < Lower (I) or else X (I) > Upper (I) then
            return Bad ("x", "must be inside the box");
         end if;
      end loop;
      return Minimize (Objective, X, Options, Work, True, Lower, Upper);
   end Powell_Bounded;
end Ricemath_Optim_Small.Generic_Powell;
