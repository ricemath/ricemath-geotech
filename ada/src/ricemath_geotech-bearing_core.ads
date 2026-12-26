with Ricemath_Geotech.Bearing_Table;
with Ricemath_Geotech.Settings;
with Ricemath_Geotech.Uncertainty;

--  The formulas of the module bearing (src/bearing.rs): each formula is written one time over a
--  forward-mode number (a value and its exact partial derivatives), so the plain value, the _U form
--  and the gradient of the _Propagate form share one code path. The public forms are in
--  Ricemath_Geotech.Bearing.
package Ricemath_Geotech.Bearing_Core is

   subtype Settings_Type is Settings.Settings_Type;

   --  The shape of the footing for the Terzaghi shape factors of Table 5-5.
   type Terzaghi_Shape is (Continuous, Square, Circular);

   type Grad_Vec is array (1 .. Max_Inputs) of Real;

   --  A value and its partial derivatives with respect to the variables 1 .. Max_Inputs.
   type Dual is record
      V : Real := 0.0;
      G : Grad_Vec := (others => 0.0);
   end record;
   type Dual_Array is array (Positive range <>) of Dual;

   function Const (X : Real) return Dual;
   function Var (X : Real; I : Positive) return Dual;

   type Triple is array (1 .. 3) of Dual;

   --  The answer of an evaluation: q_ult = c Nc Pc + q Nq Pq + 0.5 g B Ng Pg (or the one output
   --  of another function in Q).
   type Out_Rec is record
      Status   : Status_Kind := Ok;
      Argument : Names.Bounded_String := Names.Null_Bounded_String;
      Q, Tc, Tq, Tg : Dual;
      N, P     : Triple;
   end record;

   function Terzaghi
     (X : Dual_Array; Shape : Terzaghi_Shape; Local : Boolean; Table : Bearing_Table.Table_52)
      return Out_Rec;                           --  c, q, gamma, b, phi, local shear fraction
   function Meyerhof (X : Dual_Array) return Out_Rec;  --  c, q, gamma, b, l, df, phi, theta
   function Hansen (X : Dual_Array) return Out_Rec;    --  c, q, gamma, b, l, df, phi, v, h, ca, eta, beta
   function General (X : Dual_Array) return Out_Rec;   --  c, q, gamma, b, nc, nq, ng, pc, pq, pg
   --  gamma, gamma_sat, df, b, dw, unit weight of water. Which is 1 for the surcharge, 2 for the weight.
   function Groundwater (X : Dual_Array; Which : Positive) return Out_Rec;
   function Gross (X : Dual_Array) return Out_Rec;    --  q_ult, q_applied
   function Net (X : Dual_Array) return Out_Rec;      --  q_ult, q_applied, q0

   --  The evaluation with the derivatives, in the form of Uncertainty.Propagate. N is the number of
   --  inputs; Water and Local say that the variable 6 is a setting.
   function To_Eval (O : Out_Rec; N : Positive; Water : Boolean := False; Local : Boolean := False)
      return Uncertainty.Eval;

end Ricemath_Geotech.Bearing_Core;
