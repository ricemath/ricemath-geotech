with Ricemath_Geotech.Settings;
with Ricemath_Geotech.Uncertainty;

--  The formulas of the module liquefaction (src/liquefaction.rs): values and exact derivatives.
package Ricemath_Geotech.Liquefaction_Core is

   use Ricemath_Geotech.Uncertainty;
   subtype Settings_Type is Settings.Settings_Type;

   --  Inputs: equivalent_stress_fraction, a_max_over_g, sigma_v, sigma_v_eff, r_d.
   function Eval_Csr (S : Settings_Type; V : Real_Array) return Eval;
   function Eval_Msf (S : Settings_Type; V : Real_Array) return Eval;
   function Eval_Safety (S : Settings_Type; V : Real_Array) return Eval;

end Ricemath_Geotech.Liquefaction_Core;
