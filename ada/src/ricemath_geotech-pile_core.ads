with Ricemath_Geotech.Settings;
with Ricemath_Geotech.Uncertainty;

--  The formulas of the module pile (src/pile.rs): values and exact derivatives.
--  The public forms are in Ricemath_Geotech.Pile.
package Ricemath_Geotech.Pile_Core is

   use Ricemath_Geotech.Uncertainty;
   subtype Settings_Type is Settings.Settings_Type;

   function Eval_Alpha_Side (S : Settings_Type; V : Real_Array) return Eval;
   function Eval_Beta (S : Settings_Type; V : Real_Array) return Eval;
   function Eval_Beta_Side (S : Settings_Type; V : Real_Array) return Eval;
   function Eval_Tip (S : Settings_Type; V : Real_Array) return Eval;
   function Eval_Allowable (S : Settings_Type; V : Real_Array) return Eval;
   function Eval_Alpha_Transition (S : Settings_Type; V : Real_Array) return Eval;
   function Eval_Block (S : Settings_Type; V : Real_Array) return Eval;
   function Eval_Group (S : Settings_Type; V : Real_Array) return Eval;

end Ricemath_Geotech.Pile_Core;
