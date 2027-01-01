--  The settings of the library. Defaults are the lines of spec/settings.tsv.
with Interfaces;
with Ricemath_Geotech.Settings_Data;
package Ricemath_Geotech.Settings is

   subtype Constant_Values is Settings_Data.Constant_Values;
   subtype Constant_Id is Settings_Data.Constant_Id;
   subtype Info_Field is Settings_Data.Info_Field;
   type Config_Status is (Success, Unknown_Key, Unknown_Set, Bad_Number, Out_Of_Range,
      Negative_Std_Dev, Bad_Syntax, Too_Deep, Duplicate_Key, Duplicate_Section, Not_Supported);
   type Config_Result is record
      Status : Config_Status := Success;
      Line : Natural := 0;
      Applied : Natural := 0;
   end record;

   type Settings_Type is record
      Constants : Constant_Values := Settings_Data.Default_Constants;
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

   --  Named access returns a status; a failed write leaves S unchanged.
   procedure Get (S : Settings_Type; Key : String; Value : out Measured; Item : out Config_Result);
   procedure Set (S : in out Settings_Type; Key : String; Value : Measured; Item : out Config_Result);
   procedure Set_Fraction (S : in out Settings_Type; Key : String;
      Num, Den : Interfaces.Integer_64; Item : out Config_Result);
   procedure Set_Named (S : in out Settings_Type; Key, Set_Key : String; Item : out Config_Result);
   function Validate (S : Settings_Type) return Config_Result;
   function Info_Count return Natural;
   --  Metadata uses one-based indices; an invalid index returns an empty string.
   function Info (Index : Positive; Field : Info_Field) return String;
   function Info_Exact (Index : Positive) return Boolean;
   procedure Apply_Yaml (S : in out Settings_Type; Text : String; Item : out Config_Result);
   function Yaml (S : Settings_Type) return String;
   function Fingerprint (S : Settings_Type) return Interfaces.Unsigned_64;

end Ricemath_Geotech.Settings;
