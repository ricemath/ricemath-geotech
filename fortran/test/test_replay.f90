! Replays the reference files of tests/data (read in place) and gives each function an invalid input.
program test_replay
  use, intrinsic :: iso_c_binding
  use test_util
  use replay_table
  implicit none
  character(len=*), parameter :: files(*) = [character(len=12) :: 'soil', 'bearing', 'wall', 'settlement', &
                                              'slope', 'pile', 'liquefaction', 'slices']
  integer :: nfail, i, compared
  nfail = 0
  compared = 0
  do i = 1, size(files)
    call replay_file('../tests/data/' // trim(files(i)) // '.tsv', compared, nfail)
  end do
  call check(compared > 0, 'no reference row was compared', nfail)
  print '(a,i0,a)', 'replayed ', compared, ' reference rows'
  call run_invalid(nfail)
  call finish(nfail, 'test_replay')

contains

  subroutine replay_file(path, compared, nfail)
    character(len=*), intent(in) :: path
    integer, intent(inout) :: compared, nfail
    character(len=:), allocatable :: text, line, f
    integer :: pos, n, ios, k
    logical :: ok, handled
    real(c_double) :: args(32), want, got, tol
    integer(c_int32_t) :: st
    call read_text(path, text)
    pos = 1
    do
      line = next_line(text, pos, ok)
      if (.not. ok) exit
      if (len(line) == 0) cycle
      if (field(line, 1) == 'name') cycle
      f = replace_all(field(line, 2), ';', ' ')
      n = 0
      k = 1
      do while (k <= len_trim(f))
        if (f(k:k) == ' ') then
          k = k + 1
          cycle
        end if
        n = n + 1
        if (n > size(args)) exit
        read (f(k:), *, iostat=ios) args(n)
        if (ios /= 0) exit
        k = k + index(f(k:), ' ') - 1
        if (index(f(k:), ' ') == 0) exit
      end do
      read (field(line, 3), *, iostat=ios) want
      if (ios /= 0) cycle
      call replay_row(field(line, 1), args, n, got, st, handled)
      if (.not. handled) cycle
      compared = compared + 1
      call check(st == 0, trim(path) // ' ' // field(line, 1) // ' status', nfail)
      tol = 1.0e-9_c_double * max(abs(want), 1.0e-300_c_double)
      call check(got == want .or. abs(got - want) <= tol, &
                 trim(path) // ' ' // field(line, 1) // ' ' // field(line, 2), nfail)
    end do
  end subroutine replay_file
end program test_replay
