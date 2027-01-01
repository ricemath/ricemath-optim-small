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
   --  Data: N points, M x values and Q y values of a point. X and Sigma_X
   --  hold N M values, Y and Sigma_Y hold N Q values, row by row. With a
   --  covariance (Odr_Fit_Cov), Blocks holds one symmetric matrix of side
   --  M + Q for each point, in the order [Sxx Sxy; Sxy' Syy]. Fixed, Lower
   --  and Upper of Odr_Fixed have P values each, or length 0 for none.
   --  Model (X, Beta, Out_V) writes the Q values. Deriv (X, Beta, G, Xd)
   --  writes G = df/dbeta (Q by P) and Xd = df/dx (Q by M), row by row,
   --  at the true point. Every vector starts at index 0.
   type Model_Access is
     not null access procedure (X, Beta : Vector; Out_V : out Vector);
   type Deriv_Access is
     not null access procedure (X, Beta : Vector; G, Xd : out Vector);
   --  Formula: n m + 2 p p + 4 p + m m + 2 q q + 3 m q + 2 q p + 3 q
   --  + 2 m. Units: entries. Errors: none.
   function Odr_Work_Len (N, P, M, Q : Natural) return Long_Long_Integer;
   --  Fits Beta (in place) with analytic derivatives. Shift (N M values)
   --  gets the corrections of x and Cov (P P values) the covariance A^-1
   --  (NaN when singular). Errors: Invalid_Input (beta, m, q, n, x, y,
   --  sigma_x, sigma_y, delta, cov, work or an option),
   --  Not_Positive_Definite (Column is the point), Non_Finite_Value,
   --  Iteration_Limit.
   function Odr_Fit
     (Model                  : Model_Access;
      Deriv                  : Deriv_Access;
      N, M, Q                : Natural;
      X, Y, Sigma_X, Sigma_Y : Vector;
      Beta                   : in out Vector;
      Shift                  : out Vector;
      Cov                    : out Vector;
      Options                : Types.Options_Type;
      Work                   : Vector) return Fit_Result
   with
     Pre =>
       Beta'First = 0
       and then Shift'First = 0
       and then Cov'First = 0
       and then Work'First = 0;
   --  As Odr_Fit with a full covariance matrix for each point.
   function Odr_Fit_Cov
     (Model        : Model_Access;
      Deriv        : Deriv_Access;
      N, M, Q      : Natural;
      X, Y, Blocks : Vector;
      Beta         : in out Vector;
      Shift        : out Vector;
      Cov          : out Vector;
      Options      : Types.Options_Type;
      Work         : Vector) return Fit_Result
   with
     Pre =>
       Beta'First = 0
       and then Shift'First = 0
       and then Cov'First = 0
       and then Work'First = 0;
   --  As Odr_Fit with forward differences instead of Deriv.
   function Odr_Fit_FD
     (Model                  : Model_Access;
      N, M, Q                : Natural;
      X, Y, Sigma_X, Sigma_Y : Vector;
      Beta                   : in out Vector;
      Shift                  : out Vector;
      Cov                    : out Vector;
      Options                : Types.Options_Type;
      Work                   : Vector) return Fit_Result
   with
     Pre =>
       Beta'First = 0
       and then Shift'First = 0
       and then Cov'First = 0
       and then Work'First = 0;
   --  As Odr_Fit for an implicit model f (x, beta) = 0: Q is 1 and Y and
   --  Sigma_Y are ignored.
   function Odr_Fit_Implicit
     (Model                  : Model_Access;
      Deriv                  : Deriv_Access;
      N, M, Q                : Natural;
      X, Y, Sigma_X, Sigma_Y : Vector;
      Beta                   : in out Vector;
      Shift                  : out Vector;
      Cov                    : out Vector;
      Options                : Types.Options_Type;
      Work                   : Vector) return Fit_Result
   with
     Pre =>
       Beta'First = 0
       and then Shift'First = 0
       and then Cov'First = 0
       and then Work'First = 0;
   --  As Odr_Fit with fixed parameters and bounds. Errors also:
   --  Invalid_Input (fixed, lower, upper).
   function Odr_Fixed
     (Model                  : Model_Access;
      Deriv                  : Deriv_Access;
      N, M, Q                : Natural;
      X, Y, Sigma_X, Sigma_Y : Vector;
      Fixed                  : Flags;
      Lower, Upper           : Vector;
      Beta                   : in out Vector;
      Shift                  : out Vector;
      Cov                    : out Vector;
      Options                : Types.Options_Type;
      Work                   : Vector) return Fit_Result
   with
     Pre =>
       Beta'First = 0
       and then Shift'First = 0
       and then Cov'First = 0
       and then Work'First = 0;
   --  Built-in models: 0 line, 1 polynomial (1 to 6 coefficients),
   --  2 a exp (b x), 3 a x**b, 4 implicit circle (cx, cy, radius).
   --  M and Q are inferred; other arguments and errors are as Odr_Fit.
   --  Invalid model or parameter count reports model or beta first.
   function Odr_Fit_Model
     (Model, N               : Natural;
      X, Y, Sigma_X, Sigma_Y : Vector;
      Beta                   : in out Vector;
      Shift                  : out Vector;
      Cov                    : out Vector;
      Options                : Types.Options_Type;
      Work                   : Vector) return Fit_Result
   with
     Pre =>
       Beta'First = 0
       and then Shift'First = 0
       and then Cov'First = 0
       and then Work'First = 0;
end Ricemath_Optim_Small.Generic_Odr;
