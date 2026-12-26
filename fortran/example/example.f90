program example
  use, intrinsic :: iso_c_binding, only: c_double, c_int32_t
  use ricemath_geotech
  implicit none
  real(c_double) :: e, dry
  type(uncertain) :: u
  type(geotech_settings) :: s
  integer(c_int32_t) :: st
  character(len=120) :: msg

  ! A plain call: the void ratio of a soil with a porosity of 0.25.
  call void_ratio_from_porosity(0.25_c_double, e)
  print '(a,f8.6)', 'void ratio: ', e

  ! The same call with an uncertainty: a measured number has a value and a standard deviation.
  call void_ratio_from_porosity(measured(0.25_c_double, 0.01_c_double), u)
  print '(a,f8.6,a,f8.6)', 'void ratio: ', u%value, ' +- ', u%std_dev

  ! A setting: the unit weight of water is 9806.65 N/m3 until the caller changes it.
  call unit_weight_dry(2.65_c_double, 0.6_c_double, dry)
  print '(a,f9.2)', 'dry unit weight, N/m3: ', dry
  call settings_default(s)
  call settings_set(s, 'unit_weight_water', 9810.0_c_double)
  call unit_weight_dry(2.65_c_double, 0.6_c_double, dry, settings=s)
  print '(a,f9.2)', 'with another setting: ', dry

  ! An error: a porosity of 2 is not possible. Without `stat` the program would stop.
  call void_ratio_from_porosity(2.0_c_double, e, stat=st, errmsg=msg)
  print '(a,i0)', 'status: ', st
  print '(a)', trim(msg)
end program example
