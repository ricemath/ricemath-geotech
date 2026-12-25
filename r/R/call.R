.state <- new.env(parent = emptyenv())

.call_function <- function(name, args, settings, std_dev) {
  form <- .forms[[name]]
  names(args) <- form$args
  for (a in form$args) {
    v <- args[[a]]
    if (!is.numeric(v) && !is.logical(v)) {
      stop(ricemath_geotech_error("BadType", a, "a numeric vector is needed"))
    }
    args[[a]] <- as.double(v)
  }
  s <- if (is.null(settings)) .state$default else settings
  if (!inherits(s, "ricemath_geotech_settings")) {
    stop(ricemath_geotech_error("BadType", "settings", "a settings object is needed"))
  }
  sds <- NULL
  if (!is.null(std_dev)) {
    if (!form$uncertain) {
      stop(ricemath_geotech_error("Unavailable", "std_dev", "this function has no uncertain form"))
    }
    if (!is.list(std_dev)) std_dev <- as.list(std_dev)
    if (length(std_dev) != length(form$args)) {
      stop(ricemath_geotech_error("Length", "std_dev", "one standard deviation for each input is needed"))
    }
    sds <- lapply(std_dev, as.double)
    if (any(vapply(sds, length, 1L) == 0L)) {
      stop(ricemath_geotech_error("Length", "std_dev", "a standard deviation is empty"))
    }
  }
  r <- .Call(rmg_eval, name, s$block, unname(args), if (is.null(sds)) NULL else unname(sds))
  if (!is.null(r$error)) .raise(r$error, r$index)
  out <- r[[1]]
  if (!is.null(sds)) {
    return(structure(list(value = out$value, std_dev = out$std_dev, warning = r[[2]]),
                     class = "ricemath_uncertain"))
  }
  if (length(out) == 1L) out[[1]] else out
}

#' @export
print.ricemath_uncertain <- function(x, ...) {
  cat(sprintf("%s +- %s", format(x$value, digits = 15), format(x$std_dev, digits = 6)), sep = "\n")
  invisible(x)
}
