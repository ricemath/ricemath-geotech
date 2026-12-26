! Coverage: each function of the C header has an interface and a Fortran call; each `_u` and
! `_propagate` form of the header has its Fortran form. The names are read from the header.
program test_coverage
  use, intrinsic :: iso_c_binding
  use test_util
  implicit none
  character(len=:), allocatable :: header, capi, funcs, core, line, name, stem
  integer :: pos, nfail, found, e, nu
  logical :: ok
  nfail = 0
  found = 0
  call read_text('../capi/include/ricemath_geotech.h', header)
  call read_text('src/ricemath_geotech_capi.f90', capi)
  call read_text('src/ricemath_geotech_functions.f90', funcs)
  call read_text('src/ricemath_geotech_core.f90', core)
  pos = 1
  do
    line = next_line(header, pos, ok)
    if (.not. ok) exit
    if (index(line, 'int32_t rm_geotech_') /= 1 .and. index(line, 'size_t rm_geotech_') /= 1) cycle
    e = index(line, 'rm_geotech_')
    name = line(e + 11:index(line, '(') - 1)
    found = found + 1
    call check(index(capi, 'bind(C, name="rm_geotech_' // name // '")') > 0, 'no interface for ' // name, nfail)
    if (index(name, 'settings_') == 1) then
      call check(index(core, 'c_' // name // '(') > 0, 'no Fortran call for ' // name, nfail)
    else
      call check(index(funcs, 'c_' // name // '(') > 0, 'no Fortran call for ' // name, nfail)
    end if
    nu = len(name)
    if (nu > 2) then
      if (name(nu - 1:) == '_u') then
        stem = name
        if (index(stem, '_with_u') > 0) stem = replace_all(stem, '_with_u', '_u')
        stem = stem(:len(stem) - 2)
        call check(index(funcs, 'subroutine ' // stem // '_measured(') > 0 .or. &
                   index(funcs, 'subroutine ' // stem // '_u(') > 0 .or. &
                   index(funcs, 'subroutine ' // stem // '(') > 0, 'no uncertain form for ' // name, nfail)
      end if
    end if
    if (nu > 10) then
      if (name(nu - 9:) == '_propagate') then
        call check(index(funcs, 'subroutine ' // name // '(') > 0, 'no propagate form for ' // name, nfail)
      end if
    end if
  end do
  call check(found > 0, 'no function found in the C header', nfail)
  print '(a,i0,a)', 'read ', found, ' functions of the C header'
  call finish(nfail, 'test_coverage')
end program test_coverage
