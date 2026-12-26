--  The settings of the library. Defaults are the lines of spec/settings.tsv.
package Ricemath_Geotech.Settings is

   type Settings_Type is record
      Unit_Weight_Water          : Measured := (Value => 9806.65, Std_Dev => 0.0);
      Local_Shear_Fraction       : Measured := (Value => 2.0 / 3.0, Std_Dev => 0.0);
      Equivalent_Stress_Fraction : Measured := (Value => 0.65, Std_Dev => 0.0);
   end record;

   Default : constant Settings_Type := (others => <>);

   --  A named set for the exponent of the magnitude scaling factor (src/settings.rs, MsfSet).
   --  Valid_Max_M is the highest magnitude of the stated range (Real'Last when there is none).
   type Msf_Set is record
      N           : Real;
      Valid_Max_M : Real;
   end record;

   --  The lower bound of the 1996 NCEER workshop range: n = -2.56 for every magnitude.
   Nceer_Lower : constant Msf_Set := (N => -64.0 / 25.0, Valid_Max_M => Real'Last);
   --  The upper bound of the 1996 NCEER workshop range: n = -3.3 for M at or below 7.5.
   Nceer_Upper : constant Msf_Set := (N => -33.0 / 10.0, Valid_Max_M => 7.5);

end Ricemath_Geotech.Settings;
