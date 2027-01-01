.make_settings <- function(block, origin = list()) {
  structure(list(block = block, origin = origin), class = "ricemath_geotech_settings")
}

.state_lines <- function(s) {
  y <- strsplit(.Call(rmg_settings_yaml, s$block), "\n", fixed = TRUE)[[1]][-1]
  out <- list()
  block <- ""
  for (line in y) {
    m <- regmatches(line, regexec("^(\\s*)([A-Za-z_][A-Za-z0-9_.]*):\\s*([^#]*?)\\s*(?:#\\s*(.*))?$", line, perl = TRUE))[[1]]
    if (length(m) == 0) next
    indent <- nchar(m[2]); key <- m[3]; val <- m[4]; cite <- if (length(m) >= 5) m[5] else ""
    if (indent <= 2) {
      block <- if (nzchar(val)) "" else key
      if (nzchar(val)) out[[key]] <- c(val, cite)
    } else if (nzchar(block)) {
      out[[paste0(block, ".", key)]] <- c(val, cite)
    }
  }
  out
}

.apply <- function(s, kind, a, b = NULL, origin, source = "") {
  before <- .state_lines(s)
  r <- .Call(rmg_settings_apply, s$block, kind, a, b)
  if (!is.null(r[[3]])) .raise(r[[3]], 0L, source)
  new <- .make_settings(r[[1]], s$origin)
  after <- .state_lines(new)
  for (k in names(after)) {
    if (!identical(before[[k]][1], after[[k]][1])) {
      base <- if (grepl("_sd$", k) && !is.null(after[[sub("_sd$", "", k)]])) sub("_sd$", "", k) else k
      where <- origin
      if (kind != 2L) {
        leaf <- sub("^.*\\.", "", k)
        lines <- strsplit(a, "\n", fixed = TRUE)[[1]]
        hit <- which(grepl(paste0("^\\s*(", k, "|", leaf, ")\\s*:"), lines))
        if (length(hit)) where <- paste0(origin, ", line ", hit[1])
      }
      new$origin[[base]] <- where
    }
  }
  new
}

#' Settings
#'
#' `settings()` gives the defaults (the package default when `NULL` is not wanted: use
#' `settings(default = FALSE)`). `settings_from_file()` reads a `.yml` file, `settings_from_env()` reads
#' the variables `RICEMATH_GEOTECH_*`, `set_default_settings()` replaces the settings of calls
#' that give no `settings`, `settings_yaml()` writes the config text and `describe_settings()` says
#' which number is in use, with its unit, citation and origin. The parser is the one of the C library.
#' @param default When TRUE, the current package default; when FALSE, the library defaults.
#' @param path Path of a `.yml` file.
#' @param environ A named character vector (default: the process environment).
#' @param x A settings object.
#' @param key Settings key, for example `constants.speed_of_light`.
#' @param value A number or the key of a set.
#' @param std_dev Standard deviation of the value.
#' @param as_list When TRUE, `describe_settings()` gives a list.
#' @name settings-functions
NULL

#' @rdname settings-functions
#' @export
settings <- function(default = FALSE) {
  if (default) .state$default else .make_settings(.Call(rmg_settings_new))
}

#' @rdname settings-functions
#' @export
settings_from_file <- function(path) {
  text <- tryCatch(paste(suppressWarnings(readLines(path, warn = FALSE, encoding = "UTF-8")), collapse = "\n"),
                   error = function(e) stop(ricemath_geotech_error("Unreadable", "", conditionMessage(e), source = path)))
  .apply(settings(), 0L, text, NULL, paste0("file ", path), source = path)
}

#' @rdname settings-functions
#' @export
settings_from_env <- function(environ = Sys.getenv()) {
  s <- settings()
  for (n in sort(names(environ))) {
    if (startsWith(n, "RICEMATH_GEOTECH_")) {
      s <- .apply(s, 2L, n, as.character(environ[[n]]), paste0("environment variable ", n),
                  source = paste0("environment variable ", n))
    }
  }
  s
}

#' @rdname settings-functions
#' @export
set_default_settings <- function(x) {
  if (!inherits(x, "ricemath_geotech_settings")) {
    stop(ricemath_geotech_error("BadType", "x", "a settings object is needed"))
  }
  old <- .state$default
  .state$default <- x
  invisible(old)
}

#' @rdname settings-functions
#' @export
settings_yaml <- function(x = settings(default = TRUE)) .Call(rmg_settings_yaml, x$block)

#' @rdname settings-functions
#' @export
settings_get <- function(x, key) {
  r <- .Call(rmg_settings_get, x$block, key)
  if (is.list(r)) .raise(r, 0L)
  c(value = r[1], std_dev = r[2])
}

#' @rdname settings-functions
#' @export
settings_set <- function(x, key, value, std_dev = 0) {
  r <- if (is.character(value)) .Call(rmg_settings_set, x$block, key, value, 0, TRUE)
       else .Call(rmg_settings_set, x$block, key, as.double(value), as.double(std_dev), FALSE)
  if (!is.null(r[[2]])) .raise(r[[2]], 0L)
  out <- .make_settings(r[[1]], x$origin)
  out$origin[[key]] <- "program"
  out
}

#' @rdname settings-functions
#' @export
describe_settings <- function(x = settings(default = TRUE), as_list = FALSE) {
  info <- .Call(rmg_settings_info)
  units <- stats::setNames(info[, 2], info[, 1])
  state <- .state_lines(x)
  rows <- list()
  for (key in names(state)) {
    if (grepl("_sd$", key) && !is.null(state[[sub("_sd$", "", key)]])) next
    cite <- state[[key]][2]
    if (key == "constants.set") {
      rows[["constants"]] <- list(value = state[[key]][1], std_dev = 0, unit = "-",
                                  citation = paste0("spec/constants.tsv (set ", state[[key]][1], ")"),
                                  origin = if (is.null(x$origin[[key]])) "default" else x$origin[[key]])
      next
    }
    v <- settings_get(x, key)
    u <- units[key]
    rows[[key]] <- list(value = unname(v[1]), std_dev = unname(v[2]),
                        unit = if (is.na(u) || !nzchar(u)) "-" else unname(u), citation = cite,
                        origin = if (is.null(x$origin[[key]])) "default" else x$origin[[key]])
  }
  if (as_list) return(rows)
  lines <- unlist(lapply(names(rows), function(k) {
    r <- rows[[k]]
    c(paste0(k, " = ", r$value, if (r$std_dev != 0) paste0(" +- ", r$std_dev) else "", " [", r$unit, "]"),
      paste0("    source: ", r$citation), paste0("    from: ", r$origin))
  }))
  paste0(paste(lines, collapse = "\n"), "\n")
}

.check_settings <- function(x) {
  if (!inherits(x, "ricemath_geotech_settings")) {
    stop(ricemath_geotech_error("BadType", "x", "a settings object is needed"))
  }
}

#' @rdname settings-functions
#' @export
settings_set_fraction <- function(x, key, num, den) {
  .check_settings(x)
  if (!is.character(key) || length(key) != 1L || is.na(key)) {
    stop(ricemath_geotech_error("BadType", "key", "one settings key is needed"))
  }
  for (name in c("num", "den")) {
    value <- if (name == "num") num else den
    if (!(is.double(value) || is.integer(value)) || length(value) != 1L || !is.finite(value) ||
        abs(value) > 2^53 || value != trunc(value)) {
      stop(ricemath_geotech_error("BadNumber", name, "one exact integer with absolute value at most 2^53 is needed"))
    }
  }
  r <- .Call(rmg_settings_set_fraction, x$block, key, num, den)
  if (!is.null(r[[2]])) .raise(r[[2]], 0L)
  out <- .make_settings(r[[1]], x$origin)
  out$origin[[key]] <- "program"
  out
}

#' @rdname settings-functions
#' @export
settings_validate <- function(x = settings(default = TRUE)) {
  .check_settings(x)
  error <- .Call(rmg_settings_validate, x$block)
  if (!is.null(error)) .raise(error, 0L)
  invisible(TRUE)
}

#' @rdname settings-functions
#' @export
settings_fingerprint <- function(x = settings(default = TRUE)) {
  .check_settings(x)
  result <- .Call(rmg_settings_fingerprint, x$block)
  if (is.list(result)) .raise(result, 0L)
  result
}
