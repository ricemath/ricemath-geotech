! Settings: the cases of spec/config_cases.tsv (read in place), and the calls of the settings interface.
program test_settings
  use, intrinsic :: iso_c_binding
  use ricemath_geotech
  use test_util
  implicit none
  integer :: nfail, ncases
  nfail = 0
  ncases = 0
  call replay_cases(ncases, nfail)
  call check(ncases > 0, 'no config case was read', nfail)
  print '(a,i0,a)', 'replayed ', ncases, ' config cases'
  call test_calls(nfail)
  call finish(nfail, 'test_settings')

contains

  function kind_code(name) result(code)
    character(len=*), intent(in) :: name
    integer(c_int32_t) :: code
    select case (name)
    case ('UnknownKey'); code = geotech_err_cfg_unknown_key
    case ('UnknownSet'); code = geotech_err_cfg_unknown_set
    case ('BadNumber'); code = geotech_err_cfg_bad_number
    case ('OutOfRange'); code = geotech_err_cfg_out_of_range
    case ('NegativeStdDev'); code = geotech_err_cfg_negative_std_dev
    case ('BadSyntax'); code = geotech_err_cfg_bad_syntax
    case ('TooDeep'); code = geotech_err_cfg_too_deep
    case ('DuplicateKey'); code = geotech_err_cfg_duplicate_key
    case ('DuplicateSection'); code = geotech_err_cfg_duplicate_section
    case ('NotSupported'); code = geotech_err_cfg_not_supported
    case default; code = -1
    end select
  end function kind_code

  function unescape(s) result(t)
    character(len=*), intent(in) :: s
    character(len=:), allocatable :: t
    t = replace_all(replace_all(replace_all(s, '\n', achar(10)), '\r', achar(13)), '\t', achar(9))
  end function unescape

  subroutine replay_cases(ncases, nfail)
    integer, intent(inout) :: ncases, nfail
    character(len=:), allocatable :: text, line, form, expect, checks, id, rest, one, key, vs
    type(geotech_settings) :: s
    integer :: pos, applied, k, e, sp, ios
    logical :: ok
    integer(c_int32_t) :: st
    real(c_double) :: v, sd, want_v, want_sd
    character(len=256) :: msg
    call read_text('../spec/config_cases.tsv', text)
    pos = 1
    do
      line = next_line(text, pos, ok)
      if (.not. ok) exit
      if (len(line) == 0) cycle
      if (line(1:1) == '#') cycle
      id = field(line, 1)
      form = field(line, 2)
      expect = field(line, 4)
      checks = field(line, 5)
      call settings_default(s)
      applied = -1
      if (form == 'yaml') then
        call settings_apply_yaml(s, unescape(field(line, 3)), applied, st, msg)
      else
        call settings_apply_env_text(s, unescape(field(line, 3)), applied, st, msg)
      end if
      if (expect(1:2) == 'ok') then
        read (expect(4:), *) k
        call check(st == 0, id // ' status ' // trim(msg), nfail)
        call check(applied == k, id // ' count', nfail)
      else
        sp = index(expect(7:), ' ')
        call check(st == kind_code(expect(7:6 + sp - 1)), id // ' error kind ' // expect, nfail)
        read (expect(7 + sp:), *) k
        call check(len_trim(msg) > 0, id // ' message', nfail)
      end if
      rest = checks
      do while (len(rest) > 0)
        e = index(rest, ';')
        if (e == 0) e = len(rest) + 1
        one = rest(:e - 1)
        k = index(one, '=')
        key = one(:k - 1)
        vs = one(k + 1:)
        sp = index(vs, ' ')
        read (vs(:sp - 1), *, iostat=ios) want_v
        read (vs(sp + 1:), *, iostat=ios) want_sd
        call settings_get(s, key, v, sd, st)
        call check(st == 0, id // ' get ' // key, nfail)
        call check(abs(v - want_v) <= 1.0e-15_c_double * abs(want_v), id // ' value ' // key, nfail)
        call check(abs(sd - want_sd) <= 1.0e-15_c_double * abs(want_sd), id // ' sd ' // key, nfail)
        if (e > len(rest)) exit
        rest = rest(e + 1:)
      end do
      ncases = ncases + 1
    end do
  end subroutine replay_cases

  subroutine test_calls(nfail)
    integer, intent(inout) :: nfail
    type(geotech_settings) :: s, t
    character(len=:), allocatable :: y, y2
    type(setting_info), allocatable :: info(:)
    integer(c_int64_t) :: f1, f2
    real(c_double) :: v, sd, a, b
    integer(c_int32_t) :: st
    character(len=200) :: msg
    integer :: unit, applied
    type(bearing) :: bearing_a, bearing_b
    logical :: ok_used
    call settings_default(s)
    call settings_to_yaml(s, y)
    call check(index(y, 'geotech') > 0, 'yaml text has the section', nfail)
    ! a yaml text written by the library is accepted by the parser and gives the same text
    call settings_default(t)
    call settings_apply_yaml(t, y, stat=st, errmsg=msg)
    call check(st == 0, 'own yaml accepted: ' // trim(msg), nfail)
    call settings_to_yaml(t, y2)
    call check(y == y2, 'yaml round trip', nfail)
    call settings_fingerprint(s, f1)
    call settings_fingerprint(t, f2)
    call check(f1 == f2, 'same fingerprint', nfail)
    call settings_set(t, 'constants.speed_of_light', 3.0e8_c_double, stat=st)
    call check(st == 0, 'set a number', nfail)
    call settings_fingerprint(t, f2)
    call check(f1 - f2 /= 0_c_int64_t, 'fingerprint changes with the settings', nfail)
    call settings_validate(t, st)
    call check(st == 0, 'validate', nfail)
    call settings_set(t, 'no.such_key', 1.0_c_double, stat=st, errmsg=msg)
    call check(st == geotech_err_cfg_unknown_key .and. len_trim(msg) > 0, 'unknown key', nfail)
    call settings_set_fraction(t, 'constants.gravitational_constant', 1_c_int64_t, 3_c_int64_t, st)
    call settings_get(t, 'constants.gravitational_constant', v, sd, st)
    call check(abs(v - 1.0_c_double / 3.0_c_double) < 1.0e-16_c_double, 'set_fraction', nfail)
    call settings_set_named(t, 'constants', 'codata2022', st)
    call check(st == 0, 'set_named', nfail)
    call settings_describe(info, st)
    call check(st == 0 .and. size(info) > 0, 'describe gives entries', nfail)
    call check(allocated(info(1)%key) .and. len(info(1)%key) > 0, 'describe key', nfail)
    ! a file
    open (newunit=unit, file='build/test_settings.yml', status='replace', action='write')
    write (unit, '(a)') 'geotech:'
    write (unit, '(a)') '  constants.speed_of_light: 3e8'
    close (unit)
    call settings_from_file(s, 'build/test_settings.yml', st, msg)
    call check(st == 0, 'from file: ' // trim(msg), nfail)
    call settings_get(s, 'constants.speed_of_light', v)
    call check(abs(v - 3.0e8_c_double) < 1.0_c_double, 'file value', nfail)
    call settings_apply_file(s, 'build/no_such_file.yml', applied, st, msg)
    call check(st == geotech_err_file, 'missing file', nfail)
    ! the default of the program: a call without settings uses it, a call with settings uses them
    call settings_default(s)
    call settings_set(s, 'local_shear_fraction', 0.5_c_double)
    call terzaghi_bearing_capacity(1.0e4_c_double, 1.0e4_c_double, 1.8e4_c_double, 2.0_c_double, 0.5_c_double, &
                                   geotech_shape_continuous, 1_c_int32_t, bearing_a, stat=st)
    call set_default_settings(s)
    call terzaghi_bearing_capacity(1.0e4_c_double, 1.0e4_c_double, 1.8e4_c_double, 2.0_c_double, 0.5_c_double, &
                                   geotech_shape_continuous, 1_c_int32_t, bearing_b, stat=st)
    call reset_default_settings()
    call check(abs(bearing_a%q_ult - bearing_b%q_ult) > 1.0_c_double, 'set_default changes the call', nfail)
    a = bearing_b%q_ult
    call terzaghi_bearing_capacity(1.0e4_c_double, 1.0e4_c_double, 1.8e4_c_double, 2.0_c_double, 0.5_c_double, &
                                   geotech_shape_continuous, 1_c_int32_t, bearing_b, settings=s, stat=st)
    b = bearing_b%q_ult
    call check(abs(a - b) <= 1.0e-9_c_double * abs(a), 'settings argument equals the default of the program', nfail)
    ! an environment variable name that is not for the library
    call settings_apply_env_var(s, 'PATH', '/usr/bin', used=ok_used, stat=st)
    call check(st == 0 .and. .not. ok_used, 'foreign variable is not used', nfail)
  end subroutine test_calls
end program test_settings
