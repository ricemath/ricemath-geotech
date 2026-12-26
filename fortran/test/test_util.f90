! Helpers of the tests: read a file, split text, NaN, and an error check.
module test_util
  use, intrinsic :: iso_c_binding
  use, intrinsic :: ieee_arithmetic, only: ieee_value, ieee_quiet_nan
  implicit none
contains

  function nan() result(x)
    real(c_double) :: x
    x = ieee_value(1.0_c_double, ieee_quiet_nan)
  end function nan

  subroutine read_text(path, text)
    character(len=*), intent(in) :: path
    character(len=:), allocatable, intent(out) :: text
    integer :: unit, ios
    integer(c_int64_t) :: n
    open (newunit=unit, file=path, access='stream', form='unformatted', status='old', action='read', iostat=ios)
    if (ios /= 0) error stop 'test: cannot open ' // path
    inquire (unit=unit, size=n)
    allocate (character(len=n) :: text)
    read (unit) text
    close (unit)
  end subroutine read_text

  !> The next line of the text: `pos` moves past the line feed.
  function next_line(text, pos, ok) result(line)
    character(len=*), intent(in) :: text
    integer, intent(inout) :: pos
    logical, intent(out) :: ok
    character(len=:), allocatable :: line
    integer :: e
    ok = pos <= len(text)
    if (.not. ok) then
      line = ''
      return
    end if
    e = index(text(pos:), achar(10))
    if (e == 0) then
      line = text(pos:)
      pos = len(text) + 1
    else
      line = text(pos:pos + e - 2)
      pos = pos + e
    end if
  end function next_line

  !> Field `k` (1 based) of a line with tab separators; empty when missing.
  function field(line, k) result(f)
    character(len=*), intent(in) :: line
    integer, intent(in) :: k
    character(len=:), allocatable :: f
    integer :: i, start, cnt
    start = 1
    cnt = 1
    do i = 1, len(line)
      if (line(i:i) == achar(9)) then
        if (cnt == k) then
          f = line(start:i - 1)
          return
        end if
        cnt = cnt + 1
        start = i + 1
      end if
    end do
    if (cnt == k) then
      f = line(start:)
    else
      f = ''
    end if
  end function field

  function replace_all(text, old, new) result(t)
    character(len=*), intent(in) :: text, old, new
    character(len=:), allocatable :: t
    integer :: i
    t = ''
    i = 1
    do while (i <= len(text))
      if (i + len(old) - 1 <= len(text)) then
        if (text(i:i + len(old) - 1) == old) then
          t = t // new
          i = i + len(old)
          cycle
        end if
      end if
      t = t // text(i:i)
      i = i + 1
    end do
  end function replace_all

  !> A call with an invalid input must give a status that is not 0.
  subroutine expect_error(name, st, nfail)
    character(len=*), intent(in) :: name
    integer(c_int32_t), intent(in) :: st
    integer, intent(inout) :: nfail
    if (st == 0) then
      nfail = nfail + 1
      print '(a)', 'FAIL: no error for an invalid input: ' // name
    end if
  end subroutine expect_error

  subroutine check(ok, what, nfail)
    logical, intent(in) :: ok
    character(len=*), intent(in) :: what
    integer, intent(inout) :: nfail
    if (.not. ok) then
      nfail = nfail + 1
      print '(a)', 'FAIL: ' // what
    end if
  end subroutine check

  subroutine finish(nfail, name)
    integer, intent(in) :: nfail
    character(len=*), intent(in) :: name
    if (nfail > 0) then
      print '(a,i0,a)', name // ': ', nfail, ' checks failed'
      error stop 1
    end if
    print '(a)', name // ': all checks passed'
  end subroutine finish
end module test_util
