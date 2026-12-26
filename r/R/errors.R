.kinds <- c("1" = "NullPointer", "3" = "OutOfRange", "4" = "NotFinite", "5" = "BadStdDev",
            "6" = "BadCorrelation", "7" = "Unavailable", "8" = "BadUtf8", "10" = "BufferTooSmall",
            "11" = "BadIndex", "12" = "Length", "32" = "UnknownKey", "33" = "UnknownSet",
            "34" = "BadNumber", "35" = "OutOfRange", "36" = "NegativeStdDev", "37" = "BadSyntax",
            "38" = "TooDeep", "39" = "DuplicateKey", "40" = "DuplicateSection", "41" = "NotSupported")

#' Condition of class `ricemath_geotech_error`
#'
#' The fields are `kind`, `argument`, `reason`, `line` and `index` (the 1-based row of a vector call, or 0).
#' @param kind Name of the error kind, for example "OutOfRange".
#' @param argument Name of the argument or key.
#' @param reason Short reason.
#' @param line Line of a settings text, or 0.
#' @param index Row of the vector call, or 0.
#' @param source Name of the file or variable that was read, or "".
#' @export
ricemath_geotech_error <- function(kind, argument = "", reason = "", line = 0L, index = 0L, source = "") {
  msg <- paste0(if (nzchar(source)) paste0(source, ": ") else "",
                if (line > 0) paste0("line ", line, ": ") else "", kind,
                if (nzchar(argument)) paste0(" (", argument, ")") else "",
                if (nzchar(reason)) paste0(": ", reason) else "")
  structure(class = c("ricemath_geotech_error", "error", "condition"),
            list(message = msg, call = NULL, kind = kind, argument = argument, reason = reason,
                 line = as.integer(line), index = as.integer(index), source = source))
}

.raise <- function(d, index = 0L, source = "") {
  kind <- .kinds[as.character(d$kind)]
  if (is.na(kind)) kind <- paste0("Status", d$kind)
  stop(ricemath_geotech_error(unname(kind), d$argument, d$reason, d$line, index, source))
}
