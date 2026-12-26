.onLoad <- function(libname, pkgname) {
  s <- settings()
  config <- Sys.getenv("RICEMATH_CONFIG", "")
  if (nzchar(config)) s <- settings_from_file_on(s, config)
  env <- Sys.getenv()
  for (n in sort(names(env))) {
    if (startsWith(n, "RICEMATH_GEOTECH_")) {
      s <- .apply(s, 2L, n, env[[n]], paste0("environment variable ", n),
                  source = paste0("environment variable ", n))
    }
  }
  .state$default <- s
}

settings_from_file_on <- function(s, path) {
  text <- tryCatch(paste(suppressWarnings(readLines(path, warn = FALSE, encoding = "UTF-8")), collapse = "\n"),
                   error = function(e) stop(ricemath_geotech_error("Unreadable", "", conditionMessage(e), source = path)))
  .apply(s, 0L, text, NULL, paste0("file ", path), source = path)
}
