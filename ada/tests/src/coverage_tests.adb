with Ada.Characters.Handling;
with Ada.Containers.Indefinite_Hashed_Maps;
with Ada.Containers.Indefinite_Hashed_Sets;
with Ada.Containers.Indefinite_Ordered_Maps;
with Ada.Directories;
with Ada.Strings.Hash;
with AUnit.Assertions;
with GNAT.Regpat;
with Test_Files; use Test_Files;

package body Coverage_Tests is

   use AUnit.Assertions;

   --  The modules of src/ that Ada does not have in full yet. Remove a module from this list when
   --  its last function is in Ada: the test fails for a complete module on the list.
   Open_Modules : constant array (Positive range <>) of access constant String :=
     [new String'("bearing"), new String'("config"), new String'("liquefaction"),
      new String'("pile"), new String'("settings"), new String'("settlement"),
      new String'("slope"), new String'("wall")];

   function Is_Open (Module : String) return Boolean is
     (for some M of Open_Modules => M.all = Module);

   package String_Maps is new Ada.Containers.Indefinite_Hashed_Maps
     (String, String, Ada.Strings.Hash, "=");
   package String_Sets is new Ada.Containers.Indefinite_Hashed_Sets
     (String, Ada.Strings.Hash, "=");
   package Count_Maps is new Ada.Containers.Indefinite_Ordered_Maps (String, Natural);

   function Matches (Pattern, Line : String; Group : Positive) return String is
      use GNAT.Regpat;
      M : Match_Array (0 .. Group);
   begin
      Match (Compile (Pattern), Line, M);
      if M (0) = No_Match then
         return "";
      end if;
      return Line (M (Group).First .. M (Group).Last);
   end Matches;

   --  The module of each public function of src/*.rs (the first module that has it).
   function Rust_Functions return String_Maps.Map is
      Result : String_Maps.Map;
      Search : Ada.Directories.Search_Type;
      Item   : Ada.Directories.Directory_Entry_Type;
   begin
      Ada.Directories.Start_Search (Search, "../src", "*.rs");
      while Ada.Directories.More_Entries (Search) loop
         Ada.Directories.Get_Next_Entry (Search, Item);
         declare
            Module : constant String := Ada.Directories.Base_Name (Ada.Directories.Simple_Name (Item));
         begin
            for L of Lines (Ada.Directories.Full_Name (Item)) loop
               declare
                  Name : constant String := Matches ("^pub fn ([a-z0-9_]+)", L, 1);
               begin
                  if Name /= "" and then not Result.Contains (Name) then
                     Result.Insert (Name, Module);
                  end if;
               end;
            end loop;
         end;
      end loop;
      Ada.Directories.End_Search (Search);
      return Result;
   end Rust_Functions;

   --  The functions that the Ada packages declare, in lower case.
   function Ada_Functions return String_Sets.Set is
      Result : String_Sets.Set;
      Search : Ada.Directories.Search_Type;
      Item   : Ada.Directories.Directory_Entry_Type;
   begin
      Ada.Directories.Start_Search (Search, "src", "*.ads");
      while Ada.Directories.More_Entries (Search) loop
         Ada.Directories.Get_Next_Entry (Search, Item);
         for L of Lines (Ada.Directories.Full_Name (Item)) loop
            declare
               Name : constant String :=
                 Matches ("^\s*(function|procedure)\s+([A-Za-z0-9_]+)", L, 2);
            begin
               if Name /= "" and then not Result.Contains (Ada.Characters.Handling.To_Lower (Name)) then
                  Result.Insert (Ada.Characters.Handling.To_Lower (Name));
               end if;
            end;
         end loop;
      end loop;
      Ada.Directories.End_Search (Search);
      return Result;
   end Ada_Functions;

   procedure Coverage (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Rust      : constant String_Maps.Map := Rust_Functions;
      Have      : constant String_Sets.Set := Ada_Functions;
      Total     : Count_Maps.Map;
      Missing   : Count_Maps.Map;
      Names_Out : String_Sets.Set;
      Seen      : String_Sets.Set;
   begin
      for L of Lines ("../capi/include/ricemath_geotech.h") loop
         declare
            Name : constant String := Matches ("rm_geotech_([a-z0-9_]+)\(", L, 1);
         begin
            if Name'Length > 6 and then Name (Name'Last - 5 .. Name'Last) = "_batch" then
               null;
            elsif Name /= "" and then Rust.Contains (Name) and then not Seen.Contains (Name) then
               Seen.Insert (Name);
               declare
                  Module : constant String := Rust (Name);
               begin
                  Total.Include (Module, (if Total.Contains (Module) then Total (Module) else 0) + 1);
                  if not Have.Contains (Name) then
                     Missing.Include (Module, (if Missing.Contains (Module) then Missing (Module) else 0) + 1);
                     Names_Out.Include (Name);
                  end if;
               end;
            end if;
         end;
      end loop;
      Assert (Total.Contains ("soil") and then Total ("soil") >= 25, "the header lists the functions of soil");
      for C in Total.Iterate loop
         declare
            Module  : constant String := Count_Maps.Key (C);
            Lacking : constant Natural := (if Missing.Contains (Module) then Missing (Module) else 0);
         begin
            if Is_Open (Module) then
               Assert (Lacking > 0, "module " & Module & " is complete: remove it from the open list");
            else
               Assert (Lacking = 0, "module " & Module & " lacks" & Lacking'Image & " functions");
            end if;
         end;
      end loop;
   end Coverage;

   overriding procedure Register_Tests (T : in out Test) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Coverage'Access, "each function of the header and of a finished module is in Ada");
   end Register_Tests;

   overriding function Name (T : Test) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("coverage");
   end Name;

end Coverage_Tests;
