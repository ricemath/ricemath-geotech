! Settings, error handling and text helpers of the ricemath_geotech Fortran package.
! The settings parser is the parser of the C library; this file only calls it.
module ricemath_geotech_core
  use, intrinsic :: iso_c_binding
  use ricemath_geotech_capi
  implicit none
  private

  integer(c_int32_t), parameter, public :: geotech_err_file = 100

  !> The settings of the library. An unallocated block means the default settings.
  type, public :: geotech_settings
    integer(c_int8_t), allocatable :: block(:)
  end type geotech_settings

  !> One entry of the description of the settings.
  type, public :: setting_info
    character(len=:), allocatable :: key, unit, citation, locator, text
    logical :: exact = .false.
  end type setting_info

  type(geotech_settings), save :: module_default

  public :: raise, raise_length, settings_view, error_text, warning_text
  public :: settings_default, settings_get, settings_set, settings_set_fraction, settings_set_named
  public :: settings_apply_yaml, settings_apply_env_text, settings_apply_env_var
  public :: settings_apply_file, settings_from_file, settings_apply_environment
  public :: settings_to_yaml, settings_fingerprint, settings_validate, settings_describe
  public :: set_default_settings, reset_default_settings, default_is_set

contains

  pure function ctext(a) result(t)
    character(kind=c_char), intent(in) :: a(:)
    character(len=:), allocatable :: t
    integer :: i
    i = 1
    do while (i <= size(a))
      if (a(i) == c_null_char) exit
      i = i + 1
    end do
    allocate (character(len=i - 1) :: t)
    t = transfer(a(1:i - 1), t)
  end function ctext

  !> The words of a status of the C library.
  function status_words(status) result(t)
    integer(c_int32_t), intent(in) :: status
    character(len=:), allocatable :: t
    character(len=16) :: num
    select case (status)
    case (geotech_err_null_pointer); t = 'null pointer'
    case (geotech_err_internal); t = 'internal error'
    case (geotech_err_out_of_range); t = 'out of range'
    case (geotech_err_not_finite); t = 'not a finite number'
    case (geotech_err_bad_std_dev); t = 'bad standard deviation'
    case (geotech_err_bad_correlation); t = 'bad correlation'
    case (geotech_err_unavailable); t = 'unavailable'
    case (geotech_err_bad_utf8); t = 'bad UTF-8 text'
    case (geotech_err_misaligned); t = 'misaligned block'
    case (geotech_err_buffer_too_small); t = 'buffer too small'
    case (geotech_err_bad_index); t = 'bad index'
    case (geotech_err_length); t = 'bad length'
    case (geotech_err_cfg_unknown_key); t = 'unknown key'
    case (geotech_err_cfg_unknown_set); t = 'unknown set'
    case (geotech_err_cfg_bad_number); t = 'bad number'
    case (geotech_err_cfg_out_of_range); t = 'setting out of range'
    case (geotech_err_cfg_negative_std_dev); t = 'negative standard deviation'
    case (geotech_err_cfg_bad_syntax); t = 'bad syntax'
    case (geotech_err_cfg_too_deep); t = 'block too deep'
    case (geotech_err_cfg_duplicate_key); t = 'duplicate key'
    case (geotech_err_cfg_duplicate_section); t = 'duplicate section'
    case (geotech_err_cfg_not_supported); t = 'not supported'
    case (geotech_err_file); t = 'cannot read the file'
    case default
      write (num, '(i0)') status
      t = 'error ' // trim(num)
    end select
  end function status_words

  !> The text of an error: the argument, the words of the status and the reason of the detail.
  function error_text(det, status) result(t)
    type(error_detail), intent(in) :: det
    integer(c_int32_t), intent(in) :: status
    character(len=:), allocatable :: t
    character(len=16) :: num
    t = ctext(det%argument)
    if (len(t) > 0) t = t // ': '
    t = t // status_words(status)
    if (len(ctext(det%reason)) > 0) t = t // ' (' // ctext(det%reason) // ')'
    if (det%line > 0) then
      write (num, '(i0)') det%line
      t = t // ' (line ' // trim(num) // ')'
    end if
  end function error_text

  !> The text of the input that caused a warning of an uncertain result.
  function warning_text(u) result(t)
    type(uncertain), intent(in) :: u
    character(len=:), allocatable :: t
    t = ctext(u%warning_input)
  end function warning_text

  !> Report the status of a C call: set `stat` and `errmsg`, or stop when `stat` is absent.
  subroutine raise(status, det, name, stat, errmsg)
    integer(c_int32_t), intent(in) :: status
    type(error_detail), intent(in) :: det
    character(len=*), intent(in) :: name
    integer(c_int32_t), intent(out), optional :: stat
    character(len=*), intent(out), optional :: errmsg
    character(len=:), allocatable :: msg
    if (status == 0) then
      if (present(stat)) stat = 0
      if (present(errmsg)) errmsg = ''
      return
    end if
    msg = trim_spec(name) // ': ' // error_text(det, status)
    if (present(errmsg)) errmsg = msg
    if (present(stat)) then
      stat = status
    else
      error stop msg
    end if
  end subroutine raise

  !> The name of the call without the suffix of the specific form.
  function trim_spec(name) result(t)
    character(len=*), intent(in) :: name
    character(len=:), allocatable :: t
    integer :: n
    n = len_trim(name)
    t = name(:n)
    if (n > 5) then
      if (name(n - 4:n) == '_real') t = name(:n - 5)
    end if
    if (n > 9) then
      if (name(n - 8:n) == '_measured') t = name(:n - 9)
    end if
  end function trim_spec

  subroutine raise_length(name, stat, errmsg)
    character(len=*), intent(in) :: name
    integer(c_int32_t), intent(out), optional :: stat
    character(len=*), intent(out), optional :: errmsg
    type(error_detail) :: det
    det%argument = transfer('length' // c_null_char // repeat(' ', 25), det%argument)
    det%reason = transfer('array sizes differ' // c_null_char // repeat(' ', 29), det%reason)
    det%line = 0
    call raise(geotech_err_length, det, name, stat, errmsg)
  end subroutine raise_length

  !> Copy the settings in `local`: the argument, else the default of the program, else the library default.
  subroutine settings_view(settings, local)
    type(geotech_settings), intent(in), optional :: settings
    type(geotech_settings), intent(inout) :: local
    type(error_detail) :: det
    integer(c_int32_t) :: st
    if (present(settings)) then
      if (allocated(settings%block)) then
        local%block = settings%block
        return
      end if
    end if
    if (allocated(module_default%block)) then
      local%block = module_default%block
      return
    end if
    call settings_default(local, st)
    if (st /= 0) then
      det%line = 0
      call raise(st, det, 'settings_default')
    end if
  end subroutine settings_view

  subroutine ensure(settings)
    type(geotech_settings), intent(inout), target :: settings
    if (.not. allocated(settings%block)) allocate (settings%block(int(c_settings_size())))
    ! the block of the caller must have the alignment that the C library asks for
    if (mod(transfer(c_loc(settings%block(1)), 0_c_intptr_t), int(c_settings_align(), c_intptr_t)) /= 0) then
      error stop 'ensure: the settings block has a wrong alignment'
    end if
  end subroutine ensure

  !> Write the default settings (a new block).
  subroutine settings_default(settings, stat, errmsg)
    type(geotech_settings), intent(inout) :: settings
    integer(c_int32_t), intent(out), optional :: stat
    character(len=*), intent(out), optional :: errmsg
    type(error_detail) :: det
    integer(c_int32_t) :: st
    if (allocated(settings%block)) deallocate (settings%block)
    call ensure(settings)
    st = c_settings_default(settings%block, det)
    call raise(st, det, 'settings_default', stat, errmsg)
  end subroutine settings_default

  !> Use these settings when a call has no `settings` argument.
  subroutine set_default_settings(settings)
    type(geotech_settings), intent(in) :: settings
    module_default%block = settings%block
  end subroutine set_default_settings

  logical function default_is_set()
    default_is_set = allocated(module_default%block)
  end function default_is_set

  subroutine reset_default_settings()
    if (allocated(module_default%block)) deallocate (module_default%block)
  end subroutine reset_default_settings

  subroutine prepare(settings)
    type(geotech_settings), intent(inout) :: settings
    if (.not. allocated(settings%block)) call settings_default(settings)
  end subroutine prepare

  subroutine settings_get(settings, key, value, std_dev, stat, errmsg)
    type(geotech_settings), intent(inout) :: settings
    character(len=*), intent(in) :: key
    real(c_double), intent(out) :: value
    real(c_double), intent(out), optional :: std_dev
    integer(c_int32_t), intent(out), optional :: stat
    character(len=*), intent(out), optional :: errmsg
    type(error_detail) :: det
    type(measured) :: m
    integer(c_int32_t) :: st
    call prepare(settings)
    m = measured(0.0_c_double, 0.0_c_double)
    st = c_settings_get(settings%block, key, int(len(key), c_size_t), m, det)
    value = m%value
    if (present(std_dev)) std_dev = m%std_dev
    call raise(st, det, 'settings_get', stat, errmsg)
  end subroutine settings_get

  subroutine settings_set(settings, key, value, std_dev, stat, errmsg)
    type(geotech_settings), intent(inout) :: settings
    character(len=*), intent(in) :: key
    real(c_double), intent(in) :: value
    real(c_double), intent(in), optional :: std_dev
    integer(c_int32_t), intent(out), optional :: stat
    character(len=*), intent(out), optional :: errmsg
    type(error_detail) :: det
    integer(c_int32_t) :: st
    real(c_double) :: sd
    call prepare(settings)
    sd = 0.0_c_double
    if (present(std_dev)) sd = std_dev
    st = c_settings_set(settings%block, key, int(len(key), c_size_t), value, sd, det)
    call raise(st, det, 'settings_set', stat, errmsg)
  end subroutine settings_set

  subroutine settings_set_fraction(settings, key, num, den, stat, errmsg)
    type(geotech_settings), intent(inout) :: settings
    character(len=*), intent(in) :: key
    integer(c_int64_t), intent(in) :: num, den
    integer(c_int32_t), intent(out), optional :: stat
    character(len=*), intent(out), optional :: errmsg
    type(error_detail) :: det
    integer(c_int32_t) :: st
    call prepare(settings)
    st = c_settings_set_fraction(settings%block, key, int(len(key), c_size_t), num, den, det)
    call raise(st, det, 'settings_set_fraction', stat, errmsg)
  end subroutine settings_set_fraction

  subroutine settings_set_named(settings, key, set_key, stat, errmsg)
    type(geotech_settings), intent(inout) :: settings
    character(len=*), intent(in) :: key, set_key
    integer(c_int32_t), intent(out), optional :: stat
    character(len=*), intent(out), optional :: errmsg
    type(error_detail) :: det
    integer(c_int32_t) :: st
    call prepare(settings)
    st = c_settings_set_named(settings%block, key, int(len(key), c_size_t), set_key, &
                              int(len(set_key), c_size_t), det)
    call raise(st, det, 'settings_set_named', stat, errmsg)
  end subroutine settings_set_named

  !> Apply the section `geotech` of the text of a `.yml` file; `applied` gets the count of lines.
  subroutine settings_apply_yaml(settings, text, applied, stat, errmsg)
    type(geotech_settings), intent(inout) :: settings
    character(len=*), intent(in) :: text
    integer, intent(out), optional :: applied
    integer(c_int32_t), intent(out), optional :: stat
    character(len=*), intent(out), optional :: errmsg
    type(error_detail) :: det
    integer(c_int32_t) :: st
    integer(c_size_t) :: n
    call prepare(settings)
    n = 0
    st = c_settings_apply_yaml(settings%block, text, int(len(text), c_size_t), n, det)
    if (present(applied)) applied = int(n)
    call raise(st, det, 'settings_apply_yaml', stat, errmsg)
  end subroutine settings_apply_yaml

  !> Apply the lines `RICEMATH_GEOTECH_*` of the text of a `.env` file.
  subroutine settings_apply_env_text(settings, text, applied, stat, errmsg)
    type(geotech_settings), intent(inout) :: settings
    character(len=*), intent(in) :: text
    integer, intent(out), optional :: applied
    integer(c_int32_t), intent(out), optional :: stat
    character(len=*), intent(out), optional :: errmsg
    type(error_detail) :: det
    integer(c_int32_t) :: st
    integer(c_size_t) :: n
    call prepare(settings)
    n = 0
    st = c_settings_apply_env_text(settings%block, text, int(len(text), c_size_t), n, det)
    if (present(applied)) applied = int(n)
    call raise(st, det, 'settings_apply_env_text', stat, errmsg)
  end subroutine settings_apply_env_text

  !> Apply one environment variable; `used` is false when the name is not for this library.
  subroutine settings_apply_env_var(settings, name, value, used, stat, errmsg)
    type(geotech_settings), intent(inout) :: settings
    character(len=*), intent(in) :: name, value
    logical, intent(out), optional :: used
    integer(c_int32_t), intent(out), optional :: stat
    character(len=*), intent(out), optional :: errmsg
    type(error_detail) :: det
    integer(c_int32_t) :: st, u
    call prepare(settings)
    u = 0
    st = c_settings_apply_env_var(settings%block, name, int(len(name), c_size_t), value, &
                                  int(len(value), c_size_t), u, det)
    if (present(used)) used = (u /= 0)
    call raise(st, det, 'settings_apply_env_var', stat, errmsg)
  end subroutine settings_apply_env_var

  subroutine read_file(path, text, ok)
    character(len=*), intent(in) :: path
    character(len=:), allocatable, intent(out) :: text
    logical, intent(out) :: ok
    integer :: unit, ios
    integer(c_int64_t) :: size_bytes
    ok = .false.
    open (newunit=unit, file=path, access='stream', form='unformatted', status='old', action='read', iostat=ios)
    if (ios /= 0) return
    inquire (unit=unit, size=size_bytes)
    allocate (character(len=size_bytes) :: text)
    if (size_bytes > 0) read (unit, iostat=ios) text
    close (unit)
    ok = (ios == 0)
  end subroutine read_file

  !> Read a `.yml` file on top of the settings (a `.env` file when the name ends in `.env`).
  subroutine settings_apply_file(settings, path, applied, stat, errmsg)
    type(geotech_settings), intent(inout) :: settings
    character(len=*), intent(in) :: path
    integer, intent(out), optional :: applied
    integer(c_int32_t), intent(out), optional :: stat
    character(len=*), intent(out), optional :: errmsg
    character(len=:), allocatable :: text
    logical :: ok
    integer :: n
    call read_file(path, text, ok)
    if (.not. ok) then
      if (present(applied)) applied = 0
      if (present(errmsg)) errmsg = 'settings_apply_file: cannot read the file ' // path
      if (present(stat)) then
        stat = geotech_err_file
        return
      end if
      error stop 'settings_apply_file: cannot read the file ' // path
    end if
    if (len(path) >= 4) then
      if (path(len(path) - 3:) == '.env') then
        call settings_apply_env_text(settings, text, n, stat, errmsg)
        if (present(applied)) applied = n
        return
      end if
    end if
    call settings_apply_yaml(settings, text, n, stat, errmsg)
    if (present(applied)) applied = n
  end subroutine settings_apply_file

  !> New settings: the defaults with a `.yml` file on top.
  subroutine settings_from_file(settings, path, stat, errmsg)
    type(geotech_settings), intent(inout) :: settings
    character(len=*), intent(in) :: path
    integer(c_int32_t), intent(out), optional :: stat
    character(len=*), intent(out), optional :: errmsg
    call settings_default(settings)
    call settings_apply_file(settings, path, stat=stat, errmsg=errmsg)
  end subroutine settings_from_file

  function upper_name(key) result(t)
    character(len=*), intent(in) :: key
    character(len=:), allocatable :: t
    integer :: i, j
    t = ''
    do i = 1, len(key)
      j = iachar(key(i:i))
      if (key(i:i) == '.') then
        t = t // '__'
      else if (j >= 97 .and. j <= 122) then
        t = t // achar(j - 32)
      else
        t = t // key(i:i)
      end if
    end do
  end function upper_name

  !> Apply the variables `RICEMATH_GEOTECH_<KEY>` and `RICEMATH_GEOTECH_<KEY>_SD` of the environment.
  !> The names come from the description of the settings (and the names of the sets).
  subroutine settings_apply_environment(settings, applied, stat, errmsg)
    type(geotech_settings), intent(inout) :: settings
    integer, intent(out), optional :: applied
    integer(c_int32_t), intent(out), optional :: stat
    character(len=*), intent(out), optional :: errmsg
    type(setting_info), allocatable :: info(:)
    character(len=:), allocatable :: name, value
    character(len=256) :: buf
    integer :: i, k, pass, vlen, cnt, dot
    logical :: used
    integer(c_int32_t) :: st
    allocate (info(0))
    call settings_describe(info, st, errmsg)
    if (.not. allocated(info)) return
    if (st /= 0) then
      if (present(stat)) stat = st
      return
    end if
    cnt = 0
    do pass = 1, 2
      do i = 1, size(info)
        do k = 1, 2
          name = 'RICEMATH_GEOTECH_' // upper_name(info(i)%key)
          if (pass == 1) then
            dot = index(info(i)%key, '.')
            if (dot == 0) cycle
            name = 'RICEMATH_GEOTECH_' // upper_name(info(i)%key(:dot - 1))
            if (k == 2) cycle
          else if (k == 2) then
            name = name // '_SD'
          end if
          call get_environment_variable(trim(name), buf, vlen)
          if (vlen <= 0 .or. vlen > len(buf)) cycle
          value = buf(:vlen)
          call settings_apply_env_var(settings, name, value, used, st, errmsg)
          if (st /= 0) then
            if (present(stat)) then
              stat = st
              return
            end if
            error stop 'settings_apply_environment: ' // name
          end if
          if (used) cnt = cnt + 1
        end do
      end do
    end do
    if (present(applied)) applied = cnt
    if (present(stat)) stat = 0
    if (present(errmsg) .and. .not. present(stat)) errmsg = ''
  end subroutine settings_apply_environment

  !> The settings as config text.
  subroutine settings_to_yaml(settings, text, stat, errmsg)
    type(geotech_settings), intent(inout) :: settings
    character(len=:), allocatable, intent(out) :: text
    integer(c_int32_t), intent(out), optional :: stat
    character(len=*), intent(out), optional :: errmsg
    type(error_detail) :: det
    character(kind=c_char), allocatable :: buf(:)
    integer(c_size_t) :: need, cap
    integer(c_int32_t) :: st
    call prepare(settings)
    allocate (buf(1))
    need = 0
    st = c_settings_yaml(settings%block, buf, 0_c_size_t, need, det)
    deallocate (buf)
    allocate (buf(need))
    cap = need
    st = c_settings_yaml(settings%block, buf, cap, need, det)
    if (st == 0) then
      text = ctext(buf)
    else
      text = ''
    end if
    call raise(st, det, 'settings_to_yaml', stat, errmsg)
  end subroutine settings_to_yaml

  !> The FNV-1a fingerprint (64 bit) of the config text of the settings.
  subroutine settings_fingerprint(settings, value, stat, errmsg)
    type(geotech_settings), intent(inout) :: settings
    integer(c_int64_t), intent(out) :: value
    integer(c_int32_t), intent(out), optional :: stat
    character(len=*), intent(out), optional :: errmsg
    type(error_detail) :: det
    integer(c_int32_t) :: st
    call prepare(settings)
    value = 0
    st = c_settings_fingerprint(settings%block, value, det)
    call raise(st, det, 'settings_fingerprint', stat, errmsg)
  end subroutine settings_fingerprint

  subroutine settings_validate(settings, stat, errmsg)
    type(geotech_settings), intent(inout) :: settings
    integer(c_int32_t), intent(out), optional :: stat
    character(len=*), intent(out), optional :: errmsg
    type(error_detail) :: det
    integer(c_int32_t) :: st
    call prepare(settings)
    st = c_settings_validate(settings%block, det)
    call raise(st, det, 'settings_validate', stat, errmsg)
  end subroutine settings_validate

  subroutine info_text(index, field, text, exact, st)
    integer(c_size_t), intent(in) :: index
    integer(c_int32_t), intent(in) :: field
    character(len=:), allocatable, intent(out) :: text
    integer(c_int32_t), intent(out) :: exact, st
    type(error_detail) :: det
    character(kind=c_char), allocatable :: buf(:)
    integer(c_size_t) :: need, cap
    allocate (buf(1))
    need = 0
    exact = 0
    st = c_settings_info(index, field, buf, 0_c_size_t, need, exact, det)
    deallocate (buf)
    allocate (buf(need))
    cap = need
    st = c_settings_info(index, field, buf, cap, need, exact, det)
    if (st == 0) then
      text = ctext(buf)
    else
      text = ''
    end if
  end subroutine info_text

  !> Describe each setting: key, unit, citation, locator and text.
  subroutine settings_describe(entries, stat, errmsg)
    type(setting_info), allocatable, intent(out) :: entries(:)
    integer(c_int32_t), intent(out), optional :: stat
    character(len=*), intent(out), optional :: errmsg
    integer(c_size_t) :: n, i
    integer(c_int32_t) :: st, ex
    n = c_settings_info_count()
    allocate (entries(n))
    st = 0
    do i = 1, n
      call info_text(i - 1_c_size_t, geotech_info_key, entries(i)%key, ex, st)
      if (st /= 0) exit
      entries(i)%exact = (ex /= 0)
      call info_text(i - 1_c_size_t, geotech_info_unit, entries(i)%unit, ex, st)
      call info_text(i - 1_c_size_t, geotech_info_citation, entries(i)%citation, ex, st)
      call info_text(i - 1_c_size_t, geotech_info_locator, entries(i)%locator, ex, st)
      call info_text(i - 1_c_size_t, geotech_info_text, entries(i)%text, ex, st)
    end do
    if (present(stat)) stat = st
    if (present(errmsg)) errmsg = ''
    if (st /= 0 .and. .not. present(stat)) error stop 'settings_describe: failed'
  end subroutine settings_describe

end module ricemath_geotech_core
