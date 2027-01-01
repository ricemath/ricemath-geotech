with Ada.Command_Line;
with Ada.Text_IO;
with Ricemath_Geotech.Settings;

--  Cross-language tests compare this output with Rust's canonical text and fingerprint.
procedure Settings_Probe is
   use Ricemath_Geotech.Settings;
   S : Settings_Type := Default;
   Item : Config_Result;
begin
   if Ada.Command_Line.Argument_Count /= 0 then
      Apply_Yaml (S, Ada.Command_Line.Argument (1), Item);
      if Item.Status /= Success then
         Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Failure);
         return;
      end if;
   end if;
   Ada.Text_IO.Put_Line (Fingerprint (S)'Image);
   for C of Yaml (S) loop
      if C = ASCII.LF then
         Ada.Text_IO.New_Line;
      else
         Ada.Text_IO.Put (C);
      end if;
   end loop;
end Settings_Probe;
