with AUnit;
with AUnit.Test_Cases;

--  Does Ada have each function of the C header? A module that is not on the list of open modules
--  must be complete, and a complete module must not be on the list.
package Coverage_Tests is

   type Test is new AUnit.Test_Cases.Test_Case with null record;
   overriding procedure Register_Tests (T : in out Test);
   overriding function Name (T : Test) return AUnit.Message_String;

end Coverage_Tests;
