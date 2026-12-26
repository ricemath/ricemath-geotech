! Uncertain numbers: the `measured` form, the propagate form with correlation, and the generic name.
! The expected numbers come from the formulas of the functions (derivatives written in the comments).
program test_uncertainty
  use, intrinsic :: iso_c_binding
  use ricemath_geotech
  use test_util
  implicit none
  type(uncertain) :: u
  real(c_double) :: vals(2), sds(2), grad(2), corr(2, 2), x
  integer(c_int32_t) :: st
  character(len=120) :: msg
  integer :: nfail
  nfail = 0
  ! e = n / (1 - n): de/dn = 1 / (1 - n)**2
  call void_ratio_from_porosity(measured(0.375_c_double, 0.01_c_double), u, stat=st)
  x = 0.375_c_double / (1.0_c_double - 0.375_c_double)
  call check(st == 0 .and. abs(u%value - x) < 1.0e-12_c_double, 'generic name, measured: value', nfail)
  call check(abs(u%std_dev - 0.01_c_double / (1.0_c_double - 0.375_c_double)**2) < 1.0e-12_c_double, &
             'generic name, measured: standard deviation', nfail)
  call check(len(warning_text(u)) == 0, 'no warning', nfail)
  ! effective stress = total - pore: gradient (1, -1)
  vals = [2.0e5_c_double, 5.0e4_c_double]
  sds = [1.0e4_c_double, 5.0e3_c_double]
  call effective_vertical_stress_propagate(vals, sds, u, gradient=grad, stat=st)
  call check(st == 0, 'propagate without correlation', nfail)
  call check(abs(u%std_dev - sqrt(sds(1)**2 + sds(2)**2)) < 1.0e-6_c_double, 'independent inputs', nfail)
  call check(abs(grad(1) - 1.0_c_double) < 1.0e-9_c_double .and. abs(grad(2) + 1.0_c_double) < 1.0e-9_c_double, &
             'gradient', nfail)
  corr = reshape([1.0_c_double, 1.0_c_double, 1.0_c_double, 1.0_c_double], [2, 2])
  call effective_vertical_stress_propagate(vals, sds, u, correlation=corr, stat=st)
  call check(abs(u%std_dev - abs(sds(1) - sds(2))) < 1.0e-6_c_double, 'full correlation', nfail)
  corr(1, 2) = 2.0_c_double
  call effective_vertical_stress_propagate(vals, sds, u, correlation=corr, stat=st, errmsg=msg)
  call check(st == geotech_err_bad_correlation .and. len_trim(msg) > 0, 'bad correlation', nfail)
  sds(2) = -1.0_c_double
  call effective_vertical_stress_propagate(vals, sds, u, stat=st)
  call check(st == geotech_err_bad_std_dev, 'bad standard deviation', nfail)
  call effective_vertical_stress_propagate(vals, [1.0_c_double], u, stat=st)
  call check(st == geotech_err_length, 'length of the arrays', nfail)
  call finish(nfail, 'test_uncertainty')
end program test_uncertainty
