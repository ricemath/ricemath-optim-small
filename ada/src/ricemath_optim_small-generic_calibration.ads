with Ricemath_Optim_Small.Generic_Linalg;
with Ricemath_Optim_Small.Generic_Lm;

--  Calibration curves use elementary functions outside SPARK.
--  Parameter forms, with u = b (ln x - ln c):
--  Logistic_4: f = d + (a - d) / (1 + exp (u)), P = [a, b, ln c, d].
--  Logistic_5: f = d + (a - d) / (1 + exp (u))**g, g > 0,
--  P = [a, b, ln c, d, g]. Michaelis_Menten: f = vmax x / (km + x),
--  P = [vmax, ln km]. All vectors start at index 0.

generic
   type Real is digits <>;
   with package Types is new Generic_Types (Real);
   with package L is new Generic_Linalg (Real, Types);
   with package M is new Generic_Lm (Real, Types, L);
package Ricemath_Optim_Small.Generic_Calibration with SPARK_Mode => Off is
   type Curve_Kind is (Logistic_4, Logistic_5, Michaelis_Menten);
   --  Number of parameters: 4, 5 and 2.
   function Param_Count (C : Curve_Kind) return Positive;
   type Pair_Result (Ok : Boolean := True) is record
      case Ok is
         when True =>
            Value, Sd : Real;

         when False =>
            Error : Types.Error_Type;
      end case;
   end record;
   --  Value and its first-order standard uncertainty, or the error.
   --  Response at concentration X (above 0; Michaelis_Menten: 0 or more).
   --  Errors: Invalid_Input named p or x.
   function Curve_Value
     (C : Curve_Kind; P : L.Vector; X : Real) return Types.Result
   with Pre => P'First = 0;
   --  Writes the derivatives for each parameter into Grad, returns the
   --  value. Errors: Invalid_Input named p, x or grad.
   function Curve_Gradient
     (C : Curve_Kind; P : L.Vector; X : Real; Grad : in out L.Vector)
      return Types.Result
   with Pre => P'First = 0 and then Grad'First = 0;
   --  Start values from the data into P. Errors: Invalid_Input named x, y
   --  or p; y also when the data has no curve in it.
   procedure Curve_Start
     (C      : Curve_Kind;
      X, Y   : L.Vector;
      P      : in out L.Vector;
      Result : out L.Status)
   with Pre => X'First = 0 and then Y'First = 0 and then P'First = 0;
   --  Work length in entries for Curve_Fit and Curve_Covariance.
   function Curve_Work_Len (C : Curve_Kind; Points : Natural)
      return Long_Long_Integer;
   --  Weighted least squares, weights 1/s^2 (ones for none). The cost in
   --  the result is 1/2 sum w r^2. Errors: Invalid_Input, Non_Finite_Value,
   --  Iteration_Limit.
   function Curve_Fit
     (C       : Curve_Kind;
      X, Y    : L.Vector;
      Weights : L.Vector;
      P       : in out L.Vector;
      Options : Types.Options_Type;
      Work    : L.Vector) return M.Fit_Result
   with
     Pre =>
       X'First = 0
       and then Y'First = 0
       and then Weights'First = 0
       and then P'First = 0
       and then Work'First = 0;
   --  Covariance N by N of the fitted P, N = Param_Count. Errors:
   --  Invalid_Input, Not_Positive_Definite.
   procedure Curve_Covariance
     (C       : Curve_Kind;
      X       : L.Vector;
      Weights : L.Vector;
      P       : L.Vector;
      Cost    : Real;
      Cov     : in out L.Vector;
      Work    : L.Vector;
      Result  : out L.Status)
   with
     Pre =>
       X'First = 0
       and then Weights'First = 0
       and then P'First = 0
       and then Cov'First = 0
       and then Work'First = 0;
   --  Response at X and its standard uncertainty from Cov (N by N).
   function Curve_Value_U
     (C : Curve_Kind; P, Cov : L.Vector; X : Real) return Pair_Result
   with Pre => P'First = 0 and then Cov'First = 0;
   --  Concentration for the signal Y, strictly between the plateaus
   --  (Michaelis_Menten: 0 and vmax). Error: Invalid_Input named y.
   function Curve_Inverse
     (C : Curve_Kind; P : L.Vector; Y : Real) return Types.Result
   with Pre => P'First = 0;
   --  Concentration and its standard uncertainty from Cov and Sigma_Y
   --  (standard uncertainty of the signal, 0 or more).
   function Curve_Inverse_U
     (C : Curve_Kind; P, Cov : L.Vector; Y, Sigma_Y : Real)
      return Pair_Result
   with Pre => P'First = 0 and then Cov'First = 0;
   --  Concentration at half response. Error: Invalid_Input named p.
   function Curve_Half_Response
     (C : Curve_Kind; P : L.Vector) return Types.Result
   with Pre => P'First = 0;
   --  Half-response concentration and its standard uncertainty.
   function Curve_Half_Response_U
     (C : Curve_Kind; P, Cov : L.Vector) return Pair_Result
   with Pre => P'First = 0 and then Cov'First = 0;
end Ricemath_Optim_Small.Generic_Calibration;
