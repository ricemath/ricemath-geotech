!> The package ricemath_geotech: soil, bearing, wall, settlement, slope, pile and liquefaction calls.
!> Each call is a subroutine with optional `stat` and `errmsg`; without `stat` an error stops the program.
module ricemath_geotech
  use ricemath_geotech_capi
  use ricemath_geotech_core
  use ricemath_geotech_functions
  implicit none
  public
end module ricemath_geotech
