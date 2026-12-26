with Ricemath_Geotech.Settings;
with Ricemath_Geotech.Uncertainty;

--  The formulas of the module wall (src/wall.rs): values and exact derivatives. The public forms are
--  in Ricemath_Geotech.Wall. No function of this module uses a setting.
package Ricemath_Geotech.Wall_Core is

   use Ricemath_Geotech.Uncertainty;
   subtype Settings_Type is Settings.Settings_Type;
   subtype V_Array is Real_Array;

   --  The outputs of rankine_lateral_force.
   type Lateral_Output is (Top_Pressure, Bottom_Pressure, Force_Kept, Arm_Kept, Force_Cut, Arm_Cut);

   function Eval_Rankine_Ka (S : Settings_Type; V : V_Array) return Eval;
   function Eval_Rankine_Kp (S : Settings_Type; V : V_Array) return Eval;
   function Eval_Rankine_Tension_Crack_Depth (S : Settings_Type; V : V_Array) return Eval;
   function Eval_Coulomb_Ka (S : Settings_Type; V : V_Array) return Eval;
   function Eval_Coulomb_Kp (S : Settings_Type; V : V_Array) return Eval;
   function Eval_At_Rest_Coefficient (S : Settings_Type; V : V_Array) return Eval;
   function Eval_Mononobe_Okabe_Ka (S : Settings_Type; V : V_Array) return Eval;
   function Eval_Mononobe_Okabe_Kp (S : Settings_Type; V : V_Array) return Eval;
   function Eval_Mononobe_Okabe_Force (S : Settings_Type; V : V_Array) return Eval;
   function Eval_Overturning_Safety_Factor (S : Settings_Type; V : V_Array) return Eval;
   function Eval_Sliding_Safety_Factor (S : Settings_Type; V : V_Array) return Eval;
   function Eval_Eccentricity (S : Settings_Type; V : V_Array) return Eval;
   function Eval_Base_Pressure_Max (S : Settings_Type; V : V_Array) return Eval;
   function Eval_Base_Pressure_Min (S : Settings_Type; V : V_Array) return Eval;

   --  The lateral force: V is k, gamma, h, c, surcharge.
   function Eval_Lateral (Output : Lateral_Output; Active : Boolean; V : V_Array) return Eval;
   function Eval_Lateral_Top_Active (S : Settings_Type; V : V_Array) return Eval;
   function Eval_Lateral_Bottom_Active (S : Settings_Type; V : V_Array) return Eval;
   function Eval_Lateral_Force_Kept_Active (S : Settings_Type; V : V_Array) return Eval;
   function Eval_Lateral_Arm_Kept_Active (S : Settings_Type; V : V_Array) return Eval;
   function Eval_Lateral_Force_Cut_Active (S : Settings_Type; V : V_Array) return Eval;
   function Eval_Lateral_Arm_Cut_Active (S : Settings_Type; V : V_Array) return Eval;
   function Eval_Lateral_Top_Passive (S : Settings_Type; V : V_Array) return Eval;
   function Eval_Lateral_Bottom_Passive (S : Settings_Type; V : V_Array) return Eval;
   function Eval_Lateral_Force_Kept_Passive (S : Settings_Type; V : V_Array) return Eval;
   function Eval_Lateral_Arm_Kept_Passive (S : Settings_Type; V : V_Array) return Eval;
   function Eval_Lateral_Force_Cut_Passive (S : Settings_Type; V : V_Array) return Eval;
   function Eval_Lateral_Arm_Cut_Passive (S : Settings_Type; V : V_Array) return Eval;

   --  Plain result of an evaluation.
   function To_Result (E : Eval) return Result;

end Ricemath_Geotech.Wall_Core;
