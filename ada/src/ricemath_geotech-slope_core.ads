with Ricemath_Geotech.Settings;
with Ricemath_Geotech.Uncertainty;

--  The formulas of the infinite slope (src/slope.rs): values and exact derivatives.
package Ricemath_Geotech.Slope_Core is

   use Ricemath_Geotech.Uncertainty;
   subtype Settings_Type is Settings.Settings_Type;

   function Eval_Infinite (S : Settings_Type; V : Real_Array) return Eval;
   function Eval_Infinite_Water (S : Settings_Type; V : Real_Array) return Eval;

end Ricemath_Geotech.Slope_Core;
