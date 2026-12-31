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
      for Position in 1 .. Count loop
         declare
            I : constant Positive := (if Position <= Constant_Values'Length then Position else
               Count + Constant_Values'Length + 1 - Position);
            K : constant String := Numeric_Key (I);
            V : constant Measured := Read_Value (S, I);
            Is_Constant : constant Boolean := I <= Constant_Values'Length;
            Name : constant String := (if Is_Constant then "    " & K (11 .. K'Last) else "  " & K);
            Cite : constant String := (if Is_Constant then Constant_Citation else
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

   function Parse_Number (Text : String; Value : out Real) return Boolean is
      Slash : constant Natural := Ada.Strings.Fixed.Index (Text, "/");
      Limit : constant Interfaces.Integer_64 := 2 ** 53;
   begin
      Value := 0.0;
      if Slash = 0 then
         --  Ada numeric notation (based literals and underscores) is not config notation.
         for C of Text loop
            if C not in '0' .. '9' | '+' | '-' | '.' | 'e' | 'E' then
               return False;
            end if;
         end loop;
         Value := Real'Value (Text);
      else
         for I in Text'Range loop
            if I /= Slash and then Text (I) not in '0' .. '9'
              and then not (I = Text'First and then Text (I) in '+' | '-')
            then
               return False;
            end if;
         end loop;
         declare
            N : constant Interfaces.Integer_64 := Interfaces.Integer_64'Value (Text (Text'First .. Slash - 1));
            D : constant Interfaces.Integer_64 := Interfaces.Integer_64'Value (Text (Slash + 1 .. Text'Last));
         begin
            if N < -Limit or else N > Limit or else D < 1 or else D > Limit then
               return False;
            end if;
            Value := Real (N) / Real (D);
         end;
      end if;
      return Is_Finite (Value);
   exception
      when Constraint_Error => return False;
   end Parse_Number;

   procedure Apply_Yaml (S : in out Settings_Type; Text : String; Item : out Config_Result) is
      type Entry_Type is record
         Key, Value : Unbounded_String;
         Line : Natural := 0;
      end record;
      type Entries is array (Positive range <>) of Entry_Type;
      Pending : Entries (1 .. Text'Length);
      Used : Natural := 0;
      Copy : Settings_Type := S;
      Active, Seen_Section : Boolean := False;
      Block_Name : Unbounded_String;
      Block_Indent, Base_Indent : Natural := 0;
      Line_Number : Natural := 0;
      Start : Integer := Text'First;

      procedure Scan (Raw : String) is
         Last : Integer := Raw'Last;
         First : Integer := Raw'First;
         Quote : Character := ASCII.NUL;
      begin
         for I in Raw'Range loop
            if Quote /= ASCII.NUL then
               if Raw (I) = Quote then
                  Quote := ASCII.NUL;
               end if;
            elsif Raw (I) in '"' | ''' then
               Quote := Raw (I);
            elsif Raw (I) = '#' and then (I = Raw'First or else Raw (I - 1) in ' ' | ASCII.HT) then
               Last := I - 1;
               exit;
            end if;
         end loop;
         while First <= Last and then Raw (First) = ' ' loop
            First := First + 1;
         end loop;
         if First > Last then
            return;
         end if;
         declare
            Content : constant String := Trim (Raw (First .. Last));
            Colon : constant Natural := Ada.Strings.Fixed.Index (Content, ":");
            Indent : constant Natural := First - Raw'First;
         begin
            if Content = "" or else Content = "---" then
               return;
            end if;
            if Indent = 0 and then Content (Content'First) /= ASCII.HT then
               Active := False;
               Block_Name := Null_Unbounded_String;
               Base_Indent := 0;
               if Colon /= 0 and then Content (Content'First .. Colon - 1) = "geotech" then
                  if Seen_Section then
                     Item.Status := Duplicate_Section;
                  elsif Trim (Content (Colon + 1 .. Content'Last)) /= "" then
                     Item.Status := Not_Supported;
                  else
                     Active := True;
                     Seen_Section := True;
                  end if;
               end if;
               return;
            end if;
            if not Active then
               return;
            end if;
            if Content (Content'First) = ASCII.HT or else Colon = 0 then
               Item.Status := (if Content (Content'First) = '-' then Not_Supported else Bad_Syntax);
               return;
            end if;
            if Base_Indent = 0 then
               Base_Indent := Indent;
            end if;
            if Indent <= Block_Indent then
               Block_Name := Null_Unbounded_String;
            end if;
            if Indent > Base_Indent and then Length (Block_Name) = 0 then
               Item.Status := Too_Deep;
               return;
            end if;
            declare
               K : constant String := Trim (Content (Content'First .. Colon - 1));
               V : constant String := Trim (Content (Colon + 1 .. Content'Last));
               Full : constant String := (if Length (Block_Name) /= 0 then To_String (Block_Name) & "." & K else K);
            begin
               if V = "" then
                  if Length (Block_Name) /= 0 then
                     --  An additional block is rejected when its child is seen.
                     Block_Name := To_Unbounded_String (Full);
                  else
                     Block_Name := To_Unbounded_String (K);
                     Block_Indent := Indent;
                  end if;
                  return;
               end if;
               if Ada.Strings.Fixed.Count (Full, ".") > 1 then
                  Item.Status := Too_Deep;
                  return;
               end if;
               Used := Used + 1;
               Pending (Used) := (To_Unbounded_String
                  ((if Full = "constants.set" then "constants" else Full)), To_Unbounded_String (V), Line_Number);
               if V'Length >= 2 and then V (V'First) in '"' | ''' and then V (V'First) = V (V'Last) then
                  Pending (Used).Value := To_Unbounded_String (V (V'First + 1 .. V'Last - 1));
               elsif V (V'First) in '[' | '{' | '&' | '*' | '!' | '|' | '>' then
                  Item.Status := Not_Supported;
               end if;
               for J in 1 .. Used - 1 loop
                  if Pending (J).Key = Pending (Used).Key then
                     Item.Status := Duplicate_Key;
                  end if;
               end loop;
            end;
         end;
      end Scan;
   begin
      Item := (others => <>);
      for I in Text'First .. Text'Last + 1 loop
         if I > Text'Last or else Text (I) = ASCII.LF then
            Line_Number := Line_Number + 1;
            declare
               Last : constant Integer := (if I > Start and then Text (I - 1) = ASCII.CR then I - 2 else I - 1);
            begin
               Scan (Text (Start .. Last));
            end;
            if Item.Status /= Success then
               Item.Line := Line_Number;
               return;
            end if;
            Start := I + 1;
         end if;
      end loop;
      --  Select sets first, then values, then standard deviations, independent of text order.
      for Pass in 1 .. 3 loop
         for E of Pending (1 .. Used) loop
            declare
               K : constant String := To_String (E.Key);
               V : constant String := To_String (E.Value);
               Number : Real;
            begin
               if Pass = 1 and then K = "constants" then
                  Set_Named (Copy, K, V, Item);
               elsif (Pass = 2 and then K /= "constants" and then not Is_Sd (K))
                 or else (Pass = 3 and then Is_Sd (K))
               then
                  if Find (Base (K)) = 0 then
                     Item.Status := Unknown_Key;
                  elsif Parse_Number (V, Number) then
                     Set (Copy, K, Exact (Number), Item);
                  else
                     Item.Status := Bad_Number;
                  end if;
               end if;
               if Item.Status /= Success then
                  Item.Line := E.Line;
                  return;
               end if;
            end;
         end loop;
      end loop;
      S := Copy;
      Item.Applied := Used;
   end Apply_Yaml;
end Ricemath_Geotech.Settings;
