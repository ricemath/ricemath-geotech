with Ricemath_Geotech.Settings;
with Ricemath_Geotech.Uncertainty;

--  The formulas of the module settlement (src/settlement.rs): values and exact derivatives.
--  The public forms are in Ricemath_Geotech.Settlement.
package Ricemath_Geotech.Settlement_Core is

   use Ricemath_Geotech.Uncertainty;
   subtype Settings_Type is Settings.Settings_Type;
   subtype V_Array is Real_Array;

   function Eval_Point_Load_Stress (S : Settings_Type; V : V_Array) return Eval;
   function Eval_Line_Load_Stress (S : Settings_Type; V : V_Array) return Eval;
   function Eval_Strip_Load_Stress (S : Settings_Type; V : V_Array) return Eval;
   function Eval_Circular_Load_Stress (S : Settings_Type; V : V_Array) return Eval;
   function Eval_Circular_Load_Stress_At (S : Settings_Type; V : V_Array) return Eval;
   function Eval_Rectangular_Corner_Stress (S : Settings_Type; V : V_Array) return Eval;
   function Eval_Rectangular_Load_Stress (S : Settings_Type; V : V_Array) return Eval;
   function Eval_Primary_Consolidation_Settlement (S : Settings_Type; V : V_Array) return Eval;
   function Eval_Consolidation_Time_Factor (S : Settings_Type; V : V_Array) return Eval;
   function Eval_Degree_Of_Consolidation (S : Settings_Type; V : V_Array) return Eval;
   function Eval_Time_Factor_From_Degree (S : Settings_Type; V : V_Array) return Eval;
   function Eval_Degree_Of_Consolidation_At_Depth (S : Settings_Type; V : V_Array) return Eval;
   function Eval_Degree_Of_Consolidation_Hand (S : Settings_Type; V : V_Array) return Eval;
   function Eval_Immediate_Elastic_Settlement (S : Settings_Type; V : V_Array) return Eval;
   function Eval_Corner_Influence_Factor (S : Settings_Type; V : V_Array) return Eval;
   function Eval_Centre_Influence_Factor (S : Settings_Type; V : V_Array) return Eval;
   function Eval_Secondary_Compression_Settlement (S : Settings_Type; V : V_Array) return Eval;

   --  Plain result of an evaluation.
   function To_Result (E : Eval) return Result;

   --  The complementary error function for X >= 0 (Ada has none). Relative error about 1e-15.
   function Erfc (X : Real) return Real;

end Ricemath_Geotech.Settlement_Core;
