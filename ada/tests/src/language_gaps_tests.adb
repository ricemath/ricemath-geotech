with AUnit.Assertions; use AUnit.Assertions;
with Ada.Strings.Fixed;
with Interfaces;
with Ricemath_Geotech; use Ricemath_Geotech;
with Ricemath_Geotech.Settings; use Ricemath_Geotech.Settings;
with Ricemath_Geotech.Settings_Data;
with Ricemath_Geotech.Soil;
with Test_Files; use Test_Files;

package body Language_Gaps_Tests is
   use type Interfaces.Unsigned_64;
   use type Interfaces.Integer_64;

   procedure Batches (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Rows : constant Text_Vectors.Vector := Lines ("../tests/data/soil.tsv");
      Seen : Text_Vectors.Vector;
      Item : Result;
      Bad : Natural;
   begin
      --  Given oracle rows, when each batch runs, then it has the scalar bits and oracle accuracy.
      for Row in 2 .. Natural (Rows.Length) loop
         declare
            Col : constant Text_Vectors.Vector := Split (Rows (Row), ASCII.HT);
            Name : constant String := Col (1);
            X : constant Real_Array := Numbers (Col (2));
            Output : Real_Array (11 .. 12) := [others => -1.0];
            Expected : Result;
            Handled : Boolean := True;
         begin
            if Name = "void_ratio_from_porosity" then
               Soil.Void_Ratio_From_Porosity_Batch ([3 => X (1), 4 => X (1)], Output, Item, Bad);
               Expected := Soil.Void_Ratio_From_Porosity (X (1));
            elsif Name = "effective_vertical_stress" then
               Soil.Effective_Vertical_Stress_Batch ([3 => X (1), 4 => X (1)], [4 => X (2), 5 => X (2)], Output, Item, Bad);
               Expected := Soil.Effective_Vertical_Stress (X (1), X (2));
            elsif Name = "darcy_velocity" then
               Soil.Darcy_Velocity_Batch ([3 => X (1), 4 => X (1)], [4 => X (2), 5 => X (2)], Output, Item, Bad);
               Expected := Soil.Darcy_Velocity (X (1), X (2));
            elsif Name = "critical_hydraulic_gradient" then
               Soil.Critical_Hydraulic_Gradient_Batch ([3 => X (1), 4 => X (1)], [4 => X (2), 5 => X (2)], Output, Item, Bad);
               Expected := Soil.Critical_Hydraulic_Gradient (X (1), X (2));
            elsif Name = "unit_weight_dry" then
               Soil.Unit_Weight_Dry_Batch (Default, [3 => X (1), 4 => X (1)], [4 => X (2), 5 => X (2)], Output, Item, Bad);
               Expected := Soil.Unit_Weight_Dry (X (1), X (2));
            elsif Name = "unit_weight_saturated" then
               Soil.Unit_Weight_Saturated_Batch (Default, [3 => X (1), 4 => X (1)], [4 => X (2), 5 => X (2)], Output, Item, Bad);
               Expected := Soil.Unit_Weight_Saturated (X (1), X (2));
            elsif Name = "mohr_coulomb_shear_strength" then
               Soil.Mohr_Coulomb_Shear_Strength_Batch ([3 => X (1), 4 => X (1)], [4 => X (2), 5 => X (2)], [5 => X (3), 6 => X (3)], Output, Item, Bad);
               Expected := Soil.Mohr_Coulomb_Shear_Strength (X (1), X (2), X (3));
            else
               Handled := False;
            end if;
            if Handled then
               Assert (Item.Status = Ok and then Bad = 0, Name & ": batch status");
               Assert (Output (11) = Expected.Value and then Output (12) = Expected.Value, Name & ": batch bits");
               Assert (Rel_Ok (Output (11), Real'Value (Col (3)), 1.0E-12), Name & ": oracle value");
               if not Seen.Contains (Name) then
                  Seen.Append (Name);
               end if;
            end if;
         end;
      end loop;
      Assert (Natural (Seen.Length) = 7, "all seven batch functions replayed");
   end Batches;

   procedure Batch_Errors (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Item : Result;
      Bad : Natural;
   begin
      declare
         Output : Real_Array (7 .. 9) := [others => -1.0];
         Empty : constant Real_Array (1 .. 0) := [];
         Empty_Output : Real_Array (1 .. 0);
         S : Settings_Type := Default;
      begin
         --  Given an error in the middle, when a batch runs, then its suffix is untouched.
         Soil.Void_Ratio_From_Porosity_Batch ([3 => 0.0, 4 => 1.0, 5 => 0.0], Output, Item, Bad);
         Assert (Bad = 4 and then Item.Status = Out_Of_Range and then Argument_Name (Item) = "porosity"
                 and then Output (7) = 0.0 and then Output (8) = -1.0 and then Output (9) = -1.0,
                 "first failing input index and preserved suffix");
         Soil.Darcy_Velocity_Batch ([1.0], [1.0, 2.0], Output, Item, Bad);
         Assert (Item.Status = Out_Of_Range and then Bad = 0 and then Output (8) = -1.0,
                 "length mismatch before writes");
         Soil.Darcy_Velocity_Batch (Empty, Empty, Empty_Output, Item, Bad);
         Assert (Item.Status = Ok and then Bad = 0, "empty batch");
         S.Unit_Weight_Water.Value := -1.0;
         Soil.Unit_Weight_Dry_Batch (S, [1.0], [1.0], Output (7 .. 7), Item, Bad);
         Assert (Item.Status = Out_Of_Range and then Bad = 1, "invalid setting");
      end;
   end Batch_Errors;

   function Decode (Text : String) return String is
      Result : String (1 .. Text'Length);
      Used : Natural := 0;
      I : Integer := Text'First;
   begin
      while I <= Text'Last loop
         Used := Used + 1;
         if Text (I) = '\' and then I < Text'Last then
            I := I + 1;
            Result (Used) := (case Text (I) is
               when 'n' => ASCII.LF, when 'r' => ASCII.CR, when 't' => ASCII.HT, when others => Text (I));
         else
            Result (Used) := Text (I);
         end if;
         I := I + 1;
      end loop;
      return Result (1 .. Used);
   end Decode;

   function Status_Name (Status : Config_Status) return String is
   begin
      case Status is
         when Success => return "ok";
         when Unknown_Key => return "UnknownKey";
         when Unknown_Set => return "UnknownSet";
         when Bad_Number => return "BadNumber";
         when Out_Of_Range => return "OutOfRange";
         when Negative_Std_Dev => return "NegativeStdDev";
         when Bad_Syntax => return "BadSyntax";
         when Too_Deep => return "TooDeep";
         when Duplicate_Key => return "DuplicateKey";
         when Duplicate_Section => return "DuplicateSection";
         when Not_Supported => return "NotSupported";
      end case;
   end Status_Name;

   procedure Config_Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Count : Natural := 0;
   begin
      --  Given config cases, when YAML is applied, then status, counts, values and atomicity agree.
      for Row of Lines ("../spec/config_cases.tsv") loop
         if Row /= "" and then Row (Row'First) /= '#' then
            declare
               C : constant Text_Vectors.Vector := Split (Row, ASCII.HT);
               S : Settings_Type := Default;
               Item : Config_Result;
            begin
               if C (2) = "yaml" then
                  declare
                     Expect : constant Text_Vectors.Vector := Split (C (4), ' ');
                  begin
                     Apply_Yaml (S, Decode (C (3)), Item);
                     if Expect (1) = "ok" then
                        Assert (Item.Status = Success, C (1) & ": " & Status_Name (Item.Status));
                        Assert (Item.Applied = Natural'Value (Expect (2)), C (1) & ": applied count");
                     else
                        Assert (Status_Name (Item.Status) = Expect (2), C (1) & ": " & Status_Name (Item.Status));
                        Assert (Item.Line = Natural'Value (Expect (3)), C (1) & ": error line");
                        Assert (S = Default, C (1) & ": failure is atomic");
                     end if;
                     if Natural (C.Length) >= 5 and then C (5) /= "" then
                        for Check of Split (C (5), ';') loop
                           declare
                              Equal : constant Positive := Ada.Strings.Fixed.Index (Check, "=");
                              Values : constant Text_Vectors.Vector := Split (Check (Equal + 1 .. Check'Last), ' ');
                              Got : Measured;
                              Read_Item : Config_Result;
                           begin
                              Get (S, Check (Check'First .. Equal - 1), Got, Read_Item);
                              Assert (Read_Item.Status = Success, C (1) & ": get");
                              Assert (Rel_Ok (Got.Value, Real'Value (Values (1)), Long_Float'Model_Epsilon), C (1) & ": value");
                              Assert (Rel_Ok (Got.Std_Dev, Real'Value (Values (2)), Long_Float'Model_Epsilon), C (1) & ": sd");
                           end;
                        end loop;
                     end if;
                     Count := Count + 1;
                  end;
               end if;
            end;
         end if;
      end loop;
      Assert (Count > 0, "YAML cases replayed");
   end Config_Replay;

   procedure Settings_API (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      S : Settings_Type := Default;
      Copy : Settings_Type;
      Item : Config_Result;
      V : Measured;
      Hash : Interfaces.Unsigned_64 := 16#CBF2_9CE4_8422_2325#;
   begin
      Assert (Validate (S).Status = Success, "default validation");
      for Row of Lines ("../spec/settings.tsv") loop
         declare
            C : constant Text_Vectors.Vector := Split (Row, ASCII.HT);
         begin
            if C (1) /= "key" then
               declare
                  Found : Boolean := False;
               begin
                  for I in 1 .. Info_Count loop
                     if Info (I, Settings_Data.Key) = C (1) then
                        Found := True;
                        Assert (Info (I, Settings_Data.Unit_Name) = C (5), "metadata unit");
                        Assert (Info (I, Settings_Data.Citation) = C (8), "metadata citation");
                        Assert (Info (I, Settings_Data.Locator) = C (9), "metadata locator");
                        Assert (Info (I, Settings_Data.Description) = C (10), "metadata description");
                        Assert (Info_Exact (I) = (C (2) /= "set"), "metadata exact flag");
                     end if;
                  end loop;
                  Assert (Found, "every setting has metadata");
               end;
            end if;
         end;
      end loop;
      Set_Fraction (S, "local_shear_fraction", 2, 3, Item);
      Assert (Item.Status = Success and then S = Default, "exact default fraction");
      Set_Fraction (S, "local_shear_fraction", 1, 0, Item);
      Assert (Item.Status = Bad_Number and then S = Default, "zero denominator");
      Set_Fraction (S, "local_shear_fraction", 2 ** 53 + 1, 1, Item);
      Assert (Item.Status = Bad_Number, "fraction integer bound");
      Set (S, "unit_weight_water", (S.Unit_Weight_Water.Value, 1.0), Item);
      Get (S, "unit_weight_water_sd", V, Item);
      Assert (Item.Status = Success and then V.Value = 1.0 and then V.Std_Dev = 0.0, "sd access");
      Set (S, "unit_weight_water_sd", Exact (-1.0), Item);
      Assert (Item.Status = Negative_Std_Dev, "negative sd");
      Copy := S;
      Apply_Yaml (Copy, Yaml (S), Item);
      Assert (Item.Status = Success and then Copy = S, "YAML round trip");
      for C of Yaml (S) loop
         Hash := (Hash xor Interfaces.Unsigned_64 (Character'Pos (C))) * 16#100_0000_01B3#;
      end loop;
      Assert (Fingerprint (S) = Hash and then Fingerprint (S) /= Fingerprint (Default), "FNV of YAML bytes");
      Set_Named (S, "constants", "codata2022", Item);
      Assert (Item.Status = Success, "named constants");
      Set_Named (S, "constants", "unknown", Item);
      Assert (Item.Status = Unknown_Set, "unknown set");
      Get (S, "unknown", V, Item);
      Assert (Item.Status = Unknown_Key, "unknown get");
      S.Local_Shear_Fraction.Value := -1.0;
      Assert (Validate (S).Status = Out_Of_Range, "validate public fields");
   end Settings_API;

   overriding procedure Register_Tests (T : in out Test) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Batches'Access, "batch oracle replay");
      Register_Routine (T, Batch_Errors'Access, "batch errors and empty arrays");
      Register_Routine (T, Config_Replay'Access, "settings YAML case replay");
      Register_Routine (T, Settings_API'Access, "settings metadata and operations");
   end Register_Tests;

   overriding function Name (T : Test) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("language gaps");
   end Name;
end Language_Gaps_Tests;
