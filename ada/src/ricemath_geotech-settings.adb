with Ada.Strings.Fixed;
with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;
with Ada.Text_IO;

package body Ricemath_Geotech.Settings is
   use Settings_Data;
   use type Interfaces.Integer_64;
   use type Interfaces.Unsigned_64;
   package Real_IO is new Ada.Text_IO.Float_IO (Real);

   function Trim (S : String) return String is (Ada.Strings.Fixed.Trim (S, Ada.Strings.Both));

   function Numeric_Key (Index : Positive) return String is
   begin
      if Index <= Constant_Id'Pos (Constant_Id'Last) + 1 then
         return Constant_Key (Constant_Id'Val (Index - 1));
      end if;
      return To_String (Metadata (Index - Constant_Values'Length + 1) (Key));
   end Numeric_Key;

   Count : constant Positive := Constant_Values'Length + 3;

   function Find (Key : String) return Natural is
   begin
      for I in 1 .. Count loop
         if Numeric_Key (I) = Key then
            return I;
         end if;
      end loop;
      return 0;
   end Find;

   function Is_Sd (Key : String) return Boolean is
     (Key'Length > 3 and then Key (Key'Last - 2 .. Key'Last) = "_sd");
   function Base (Key : String) return String is
     (if Is_Sd (Key) then Key (Key'First .. Key'Last - 3) else Key);

   function Read_Value (S : Settings_Type; I : Positive) return Measured is
   begin
      if I <= Constant_Values'Length then
         return S.Constants (Constant_Id'Val (I - 1));
      end if;
      case I - Constant_Values'Length is
         when 1 => return S.Unit_Weight_Water;
         when 2 => return S.Local_Shear_Fraction;
         when others => return S.Equivalent_Stress_Fraction;
      end case;
   end Read_Value;

   procedure Get (S : Settings_Type; Key : String; Value : out Measured; Item : out Config_Result) is
      I : constant Natural := Find (Base (Key));
   begin
      Item := (others => <>);
      Value := Exact (0.0);
      if I = 0 then
         Item.Status := Unknown_Key;
      else
         Value := Read_Value (S, I);
         if Is_Sd (Key) then
            Value := Exact (Value.Std_Dev);
         end if;
      end if;
   end Get;

   procedure Set (S : in out Settings_Type; Key : String; Value : Measured; Item : out Config_Result) is
      I : constant Natural := Find (Base (Key));
      V : Measured := Value;
   begin
      Item := (others => <>);
      if I = 0 then
         Item.Status := (if Key = "constants" then Bad_Number else Unknown_Key);
         return;
      end if;
      if Is_Sd (Key) then
         V := Read_Value (S, I);
         V.Std_Dev := Value.Value;
      end if;
      if not Is_Finite (V.Value) or else V.Value <= 0.0
        or else (I > Constant_Values'Length + 1 and then V.Value > 1.0)
      then
         Item.Status := Out_Of_Range;
      elsif V.Std_Dev /= V.Std_Dev or else V.Std_Dev < 0.0 then
         Item.Status := Negative_Std_Dev;
      elsif not Is_Finite (V.Std_Dev) then
         Item.Status := Out_Of_Range;
      elsif I <= Constant_Values'Length then
         S.Constants (Constant_Id'Val (I - 1)) := V;
      else
         case I - Constant_Values'Length is
            when 1 => S.Unit_Weight_Water := V;
            when 2 => S.Local_Shear_Fraction := V;
            when others => S.Equivalent_Stress_Fraction := V;
         end case;
      end if;
   end Set;

   procedure Set_Fraction (S : in out Settings_Type; Key : String;
      Num, Den : Interfaces.Integer_64; Item : out Config_Result) is
      Limit : constant Interfaces.Integer_64 := 2 ** 53;
   begin
      Item := (Status => Bad_Number, others => <>);
      if Num < -Limit or else Num > Limit or else Den < 1 or else Den > Limit then
         return;
      end if;
      Set (S, Key, Exact (Real (Num) / Real (Den)), Item);
   end Set_Fraction;

   procedure Set_Named (S : in out Settings_Type; Key, Set_Key : String; Item : out Config_Result) is
   begin
      Item := (others => <>);
      if Key /= "constants" then
         Item.Status := Unknown_Key;
      elsif Set_Key /= "codata2022" then
         Item.Status := Unknown_Set;
      else
         S.Constants := Default_Constants;
      end if;
   end Set_Named;

   function Validate (S : Settings_Type) return Config_Result is
      Copy : Settings_Type := S;
      Item : Config_Result;
   begin
      for I in 1 .. Count loop
         Set (Copy, Numeric_Key (I), Read_Value (S, I), Item);
         if Item.Status /= Success then
            return Item;
         end if;
      end loop;
      return (others => <>);
   end Validate;

   function Info_Count return Natural is (Metadata'Length);
   function Info (Index : Positive; Field : Info_Field) return String is
     (if Index in Metadata'Range then To_String (Metadata (Index) (Field)) else "");
   function Info_Exact (Index : Positive) return Boolean is (Index in 2 .. Metadata'Last);

   --  Write the shortest decimal that reads back as the same binary64, then expand the exponent.
   function Number_Text (X : Real; Fraction : Boolean := False) return String is
      Buffer : String (1 .. 64);
      Digits_Text : Unbounded_String;
      Exponent : Integer := 0;
   begin
      if X = 0.0 then
         return (if Real'Copy_Sign (1.0, X) < 0.0 then "-0" else "0");
      end if;
      for Aft in 0 .. 16 loop
         Real_IO.Put (Buffer, abs X, Aft => Aft, Exp => 4);
         exit when Real'Value (Trim (Buffer)) = abs X;
      end loop;
      declare
         S : constant String := Trim (Buffer);
         E : constant Positive := Ada.Strings.Fixed.Index (S, "E");
      begin
         Exponent := Integer'Value (S (E + 1 .. S'Last));
         for C of S (S'First .. E - 1) loop
            if C /= '.' then
               Append (Digits_Text, C);
            end if;
         end loop;
      end;
      if Fraction and then Length (Digits_Text) > 15 and then abs X <= 1.0E9
        and then Real'Truncation (X) /= X
      then
         for Q in 2 .. 100_000 loop
            declare
               P : constant Long_Long_Integer := Long_Long_Integer (X * Real (Q));
            begin
               if Real (P) / Real (Q) = X then
                  return Trim (P'Image) & "/" & Trim (Q'Image);
               end if;
            end;
         end loop;
      end if;
      declare
         D : constant String := To_String (Digits_Text);
         Point : constant Integer := Exponent + 1;
         Sign : constant String := (if X < 0.0 then "-" else "");
      begin
         if Point <= 0 then
            return Sign & "0." & (1 .. -Point => '0') & D;
         elsif Point >= D'Length then
            return Sign & D & (1 .. Point - D'Length => '0');
         else
            return Sign & D (1 .. Point) & "." & D (Point + 1 .. D'Last);
         end if;
      end;
   end Number_Text;

   function Yaml (S : Settings_Type) return String is
      Text : Unbounded_String := To_Unbounded_String
        ("geotech:" & ASCII.LF & "  constants:" & ASCII.LF & "    set: codata2022  # codata2022" & ASCII.LF);
   begin
      for I in 1 .. Count loop
         declare
            K : constant String := Numeric_Key (I);
            V : constant Measured := Read_Value (S, I);
            Is_Constant : constant Boolean := I <= Constant_Values'Length;
            Name : constant String := (if Is_Constant then "    " & K (11 .. K'Last) else "  " & K);
            Cite : constant String := (if Is_Constant then "codata2022" else
               Info (I - Constant_Values'Length + 1, Citation));
         begin
            Append (Text, Name & ": " & Number_Text (V.Value, Is_Constant and then V.Std_Dev = 0.0)
                    & "  # " & Cite & ASCII.LF);
            if V.Std_Dev /= 0.0 then
               Append (Text, Name & "_sd: " & Number_Text (V.Std_Dev) & "  # " & Cite & ASCII.LF);
            end if;
         end;
      end loop;
      return To_String (Text);
   end Yaml;

   function Fingerprint (S : Settings_Type) return Interfaces.Unsigned_64 is
      Hash : Interfaces.Unsigned_64 := 16#CBF2_9CE4_8422_2325#;
   begin
      for C of Yaml (S) loop
         Hash := (Hash xor Interfaces.Unsigned_64 (Character'Pos (C))) * 16#100_0000_01B3#;
      end loop;
      return Hash;
   end Fingerprint;
