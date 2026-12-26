package body Ricemath_Geotech is

   function Reason (Status : Status_Kind) return String is
   begin
      case Status is
         when Ok              => return "ok";
         when Out_Of_Range    => return "the argument is outside its allowed range";
         when Not_Finite      => return "the result is not finite";
         when Bad_Std_Dev     => return "std_dev is negative, infinite or NaN";
         when Bad_Correlation => return "the correlation matrix is not valid";
         when Bad_Setting     => return "the setting is not valid";
         when Unavailable     => return "the standard deviation is not available here";
      end case;
   end Reason;

end Ricemath_Geotech;
