root <- Sys.getenv("RICEMATH_REPO_ROOT")
if (!nzchar(root)) stop("RICEMATH_REPO_ROOT is not set: run the tests through tools/r_gate.sh")
forms <- ricemathgeotech:::.forms
unescape <- function(s) {
  s <- gsub("\\n", "\n", s, fixed = TRUE)
  s <- gsub("\\r", "\r", s, fixed = TRUE)
  gsub("\\t", "\t", s, fixed = TRUE)
}
apply_text <- function(s, form, text) {
  ricemathgeotech:::.apply(s, if (form == "yaml") 0L else 1L, text, NULL, "t")
}

test_that("each case of spec/config_cases.tsv gives its result", {
  rows <- readLines(file.path(root, "spec", "config_cases.tsv"), encoding = "UTF-8")
  rows <- rows[nzchar(rows) & !startsWith(rows, "#")]
  expect_gte(length(rows), 41)
  for (row in rows) {
    cols <- c(strsplit(row, "\t", fixed = TRUE)[[1]], "")[1:5]
    id <- cols[1]
    text <- unescape(cols[3])
    words <- strsplit(cols[4], " ")[[1]]
    s <- settings()
    got <- tryCatch({
      s <- apply_text(s, cols[2], text)
      list(ok = TRUE)
    }, ricemath_geotech_error = function(e) list(ok = FALSE, e = e))
    if (words[1] == "ok") {
      expect_true(got$ok, info = id)
      n <- .Call(ricemathgeotech:::rmg_settings_apply, settings()$block,
                 if (cols[2] == "yaml") 0L else 1L, text, NULL)[[2]]
      expect_equal(n, as.integer(words[2]), info = id)
    } else {
      expect_false(got$ok, info = id)
      expect_equal(got$e$kind, words[2], info = id)
      expect_equal(got$e$line, as.integer(words[3]), info = id)
    }
    for (pair in Filter(nzchar, strsplit(cols[5], ";", fixed = TRUE)[[1]])) {
      kv <- strsplit(pair, "=", fixed = TRUE)[[1]]
      vs <- strsplit(kv[2], " ")[[1]]
      g <- settings_get(s, kv[1])
      expect_identical(unname(g), as.numeric(vs), info = paste(id, kv[1]))
    }
  }
})

test_that("reference files replay with the bits of the C call", {
  replayed <- 0
  for (f in list.files(file.path(root, "tests", "data"), full.names = TRUE)) {
    for (row in readLines(f, encoding = "UTF-8")) {
      cols <- strsplit(row, "\t", fixed = TRUE)[[1]]
      if (length(cols) < 3 || is.null(forms[[cols[1]]]) || length(forms[[cols[1]]]$fields) != 1) next
      vals <- suppressWarnings(as.numeric(strsplit(cols[2], ";", fixed = TRUE)[[1]]))
      ref <- suppressWarnings(as.numeric(cols[3]))
      if (anyNA(vals) || is.na(ref) || length(vals) != length(forms[[cols[1]]]$args)) next
      fn <- get(cols[1], envir = asNamespace("ricemathgeotech"))
      got <- do.call(fn, as.list(vals))
      # the same row inside a vector call gives the same bits
      both <- do.call(fn, lapply(vals, function(v) c(v, v)))
      expect_identical(writeBin(got, raw()), writeBin(both[1], raw()), info = cols[1])
      expect_equal(got, ref, tolerance = 1e-9, info = cols[1])
      if (forms[[cols[1]]]$uncertain) {
        u <- do.call(fn, c(as.list(vals), list(std_dev = as.list(rep(0, length(vals))))))
        expect_s3_class(u, "ricemath_uncertain")
        expect_identical(writeBin(u$value, raw()), writeBin(got, raw()), info = cols[1])
        expect_identical(u$std_dev, 0, info = cols[1])
      }
      replayed <- replayed + 1
    }
  }
  expect_gte(replayed, 40)
})

test_that("each function rejects one invalid input with a ricemath_geotech_error", {
  for (name in names(forms)) {
    fn <- get(name, envir = asNamespace("ricemathgeotech"))
    e <- tryCatch(do.call(fn, as.list(rep(NaN, length(forms[[name]]$args)))), error = function(e) e)
    expect_s3_class(e, "ricemath_geotech_error")
    expect_true(e$kind %in% c("NotFinite", "OutOfRange"), info = name)
    expect_true(is.character(e$argument) && is.character(e$reason), info = name)
  }
})

test_that("settings: defaults, set, env, file, describe, default replacement", {
  s <- settings()
  expect_equal(settings_get(s, "constants.speed_of_light")[["value"]], 299792458)
  s2 <- settings_set(s, "unit_weight_water", 9800, 5)
  expect_equal(unname(settings_get(s2, "unit_weight_water")), c(9800, 5))
  expect_equal(unname(settings_get(s, "unit_weight_water"))[1], 9806.65)
  expect_equal(settings_yaml(settings_from_env(c(RICEMATH_GEOTECH_UNIT_WEIGHT_WATER = "9800"))),
               settings_yaml(settings_set(s, "unit_weight_water", 9800)))
  f <- tempfile(fileext = ".yml")
  writeLines(c("geotech:", "  unit_weight_water: 9700"), f)
  expect_equal(unname(settings_get(settings_from_file(f), "unit_weight_water"))[1], 9700)
  d <- describe_settings(settings_from_file(f), as_list = TRUE)
  expect_match(d$unit_weight_water$origin, "line 2")
  expect_match(describe_settings(s), "source:")
  e <- tryCatch(settings_from_file(tempfile()), error = function(e) e)
  expect_s3_class(e, "ricemath_geotech_error")
  old <- set_default_settings(settings_from_file(f))
  on.exit(set_default_settings(old))
  w1 <- unit_weight_saturated(2.65, 0.6)
  w2 <- unit_weight_saturated(2.65, 0.6, settings = s)
  expect_false(identical(w1, w2))
})

test_that("an uncertain result and a vector call", {
  u <- unit_weight_dry(2.65, c(0.6, 0.7), std_dev = list(0.01, 0.02))
  expect_length(u$value, 2)
  expect_true(all(u$std_dev > 0))
  expect_error(unit_weight_dry(2.65, 0.6, std_dev = list(1)), class = "ricemath_geotech_error")
  expect_length(unit_weight_dry(numeric(0), 0.6), 0)
})

test_that("RICEMATH_CONFIG and RICEMATH_GEOTECH_* are read when the package loads", {
  f <- tempfile(fileext = ".yml")
  writeLines(c("geotech:", "  unit_weight_water: 9700"), f)
  script <- tempfile(fileext = ".R")
  writeLines("library(ricemathgeotech); cat(settings_get(settings(default = TRUE), 'unit_weight_water')[['value']])", script)
  rs <- file.path(R.home("bin"), "Rscript")
  lib <- paste0("R_LIBS=", paste(.libPaths(), collapse = ":"))
  out <- system2(rs, script, stdout = TRUE, env = c(paste0("RICEMATH_CONFIG=", f), lib))
  expect_equal(out, "9700")
  out <- system2(rs, script, stdout = TRUE,
                 env = c(paste0("RICEMATH_CONFIG=", f), "RICEMATH_GEOTECH_UNIT_WEIGHT_WATER=9600", lib))
  expect_equal(out, "9600")
})

test_that("the example of r/README.md prints the output of the page", {
  text <- paste(readLines(file.path(root, "r", "README.md"), encoding = "UTF-8"), collapse = "\n")
  expect_true(grepl("<!-- user-page -->", text, fixed = TRUE))
  code <- sub("(?s)^.*<!-- example -->\n```r\n(.*?)\n```\n.*$", "\\1", text, perl = TRUE)
  want <- sub("(?s)^.*<!-- output -->\n```text\n(.*?)\n```.*$", "\\1", text, perl = TRUE)
  got <- paste(capture.output(eval(parse(text = code), envir = new.env())), collapse = "\n")
  expect_identical(got, want)
})
