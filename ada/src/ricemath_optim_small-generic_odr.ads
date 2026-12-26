with Ricemath_Optim_Small.Generic_Linalg;

--  Curve fits with errors in x and in y (orthogonal distance
--  regression), translated from the Rust module odr. Arrays are
--  row-major and start at index 0.

generic
   type Real is digits <>;
   with package Types is new Generic_Types (Real);
   with package L is new Generic_Linalg (Real, Types);
package Ricemath_Optim_Small.Generic_Odr with SPARK_Mode => Off is
   subtype Vector is L.Vector;
   type Flags is array (Natural range <>) of Boolean;
   --  Units: S is the sum of squares, Dof is n q - p (p without the
   --  fixed parameters), Scale is S / Dof (NaN when Dof is 0).
   type Outcome_Type is record
      S                       : Real;
      Dof                     : Natural;
      Scale                   : Real;
      Iterations, Evaluations : Count;
      Stop                    : Stop_Kind;
   end record;
   type Fit_Result (Ok : Boolean := True) is record
      case Ok is
         when True =>
            Item : Outcome_Type;

         when False =>
            Error : Types.Error_Type;
      end case;
   end record;
   --  Data with standard deviations: N points, M x values and Q y values
   --  of a point. X and Sigma_X hold N M values, Y and Sigma_Y hold N Q.
   type Data_Type
     (N, M, Q : Natural; Len_X, Len_Y, Len_Sx, Len_Sy : Natural)
   is record
      X       : Vector (0 .. Len_X - 1);
      Y       : Vector (0 .. Len_Y - 1);
      Sigma_X : Vector (0 .. Len_Sx - 1);
      Sigma_Y : Vector (0 .. Len_Sy - 1);
   end record;
   --  Data with one covariance matrix of side M + Q for each point, in
   --  the order [Sxx Sxy; Sxy' Syy].
   type Data_Cov_Type (N, M, Q : Natural; Len_X, Len_Y, Len_C : Natural)
   is record
      X   : Vector (0 .. Len_X - 1);
      Y   : Vector (0 .. Len_Y - 1);
      Cov : Vector (0 .. Len_C - 1);
   end record;
   --  Fixed flags, lower and upper bounds, each of length P; a part of
   --  length 0 means none.
   type Limits_Type (Len_F, Len_L, Len_U : Natural) is record
      Fixed : Flags (0 .. Len_F - 1);
      Lower : Vector (0 .. Len_L - 1);
      Upper : Vector (0 .. Len_U - 1);
   end record;
   --  Model (X, Beta, Out_V) writes the Q values. Deriv (X, Beta, G, Xd)
   --  writes G = df/dbeta (Q by P) and Xd = df/dx (Q by M), row by row,
   --  at the true point. Every vector starts at index 0.
   type Model_Access is
     not null access procedure (X, Beta : Vector; Out_V : out Vector);
   type Deriv_Access is
     not null access procedure (X, Beta : Vector; G, Xd : out Vector);
   --  Formula: n m + 2 p p + 4 p + m m + 2 q q + 3 m q + 2 q p + 3 q
   --  + 2 m. Units: entries. Errors: none.
   function Work_Len (N, P, M, Q : Natural) return Long_Long_Integer;
   --  Fits Beta (in place) with analytic derivatives. Delta (N M values)
   --  gets the corrections of x and Cov (P P values) the covariance A^-1
   --  (NaN when singular). Errors: Invalid_Input (beta, m, q, n, x, y,
   --  sigma_x, sigma_y, delta, cov, work or an option),
   --  Not_Positive_Definite (Column is the point), Non_Finite_Value,
   --  Iteration_Limit.
   function Odr_Fit
     (Model   : Model_Access;
      Deriv   : Deriv_Access;
      Data    : Data_Type;
      Beta    : in out Vector;
      Delta   : out Vector;
      Cov     : out Vector;
      Options : Types.Options_Type;
      Work    : Vector) return Fit_Result
   with Pre => Beta'First = 0 and then Delta'First = 0
     and then Cov'First = 0 and then Work'First = 0;
   --  As Odr_Fit with a full covariance matrix for each point.
   function Odr_Fit_Cov
     (Model   : Model_Access;
      Deriv   : Deriv_Access;
      Data    : Data_Cov_Type;
      Beta    : in out Vector;
      Delta   : out Vector;
      Cov     : out Vector;
      Options : Types.Options_Type;
      Work    : Vector) return Fit_Result
   with Pre => Beta'First = 0 and then Delta'First = 0
     and then Cov'First = 0 and then Work'First = 0;
   --  As Odr_Fit with forward differences instead of Deriv.
   function Odr_Fit_FD
     (Model   : Model_Access;
      Data    : Data_Type;
      Beta    : in out Vector;
      Delta   : out Vector;
      Cov     : out Vector;
      Options : Types.Options_Type;
      Work    : Vector) return Fit_Result
   with Pre => Beta'First = 0 and then Delta'First = 0
     and then Cov'First = 0 and then Work'First = 0;
   --  As Odr_Fit for an implicit model f (x, beta) = 0: Q is 1 and Y and
   --  Sigma_Y are ignored.
   function Odr_Fit_Implicit
     (Model   : Model_Access;
      Deriv   : Deriv_Access;
      Data    : Data_Type;
      Beta    : in out Vector;
      Delta   : out Vector;
      Cov     : out Vector;
      Options : Types.Options_Type;
      Work    : Vector) return Fit_Result
   with Pre => Beta'First = 0 and then Delta'First = 0
     and then Cov'First = 0 and then Work'First = 0;
   --  As Odr_Fit with fixed parameters and bounds. Errors also:
   --  Invalid_Input (fixed, lower, upper).
   function Odr_Fixed
     (Model   : Model_Access;
      Deriv   : Deriv_Access;
      Data    : Data_Type;
      Limits  : Limits_Type;
      Beta    : in out Vector;
      Delta   : out Vector;
      Cov     : out Vector;
      Options : Types.Options_Type;
      Work    : Vector) return Fit_Result
   with Pre => Beta'First = 0 and then Delta'First = 0
     and then Cov'First = 0 and then Work'First = 0;
end Ricemath_Optim_Small.Generic_Odr;
