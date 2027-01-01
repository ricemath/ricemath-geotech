# Given generated exact fractions, when set through R, then bits and exact metadata survive.
test_that("fraction settings replay generated exact numbers without changing the input", {
  root <- Sys.getenv("RICEMATH_REPO_ROOT")
  rows <- read.delim(file.path(root, "tests", "fixtures", "exact_numbers.tsv"),
                     colClasses = "character", check.names = FALSE)
  s <- settings()
  before <- settings_yaml(s)
  for (i in which(rows$num != "-")) {
    num <- as.numeric(rows$num[i])
    den <- as.numeric(rows$den[i])
    if (num < 0) {
      expect_error(settings_set_fraction(s, "constants.speed_of_light", num, den),
                   class = "ricemath_geotech_error")
      next
    }
    changed <- settings_set_fraction(s, "constants.speed_of_light", num, den)
    value <- settings_get(changed, "constants.speed_of_light")
    bits <- paste(sprintf("%02x", as.integer(writeBin(unname(value[1]), raw(), endian = "big"))), collapse = "")
    expect_identical(bits, rows$bits[i], info = rows$id[i])
    expect_identical(unname(value[2]), 0)
    expect_identical(changed$origin[["constants.speed_of_light"]], "program")
    expect_true(settings_validate(changed))
    text <- settings_yaml(changed)
    replay <- ricemathgeotech:::.apply(settings(), 0L, text, NULL, "test")
    fingerprint <- settings_fingerprint(changed)
    expect_match(fingerprint, "^[0-9a-f]{16}$")
    expect_identical(settings_fingerprint(replay), fingerprint)
    expect_false(identical(settings_fingerprint(s), fingerprint))
  }
  expect_identical(settings_yaml(s), before)
  expect_true(settings_validate(s))
  expect_identical(settings_fingerprint(s), settings_fingerprint(settings()))
})

# Given invalid fraction arguments, when called, then errors preserve the original settings.
test_that("fraction settings reject invalid arguments atomically", {
  s <- settings()
  before <- settings_yaml(s)
  bad <- list(numeric(), c(1, 2), NA_real_, Inf, NaN, 1 / 2, 2^54, "1", 1 + 1i)
  for (value in bad) {
    expect_error(settings_set_fraction(s, "unit_weight_water", value, 1),
                 class = "ricemath_geotech_error")
    expect_error(settings_set_fraction(s, "unit_weight_water", 1, value),
                 class = "ricemath_geotech_error")
  }
  expect_error(settings_set_fraction(s, "unit_weight_water", 1, 0),
               class = "ricemath_geotech_error")
  expect_error(settings_set_fraction(s, "unit_weight_water", 1, -1),
               class = "ricemath_geotech_error")
  expect_error(settings_set_fraction(s, "unknown", 1, 1), class = "ricemath_geotech_error")
  expect_error(settings_set_fraction(s, character(), 1, 1), class = "ricemath_geotech_error")
  expect_identical(settings_yaml(s), before)
  expect_error(settings_validate(NULL), class = "ricemath_geotech_error")
  expect_error(settings_fingerprint(NULL), class = "ricemath_geotech_error")
  expect_error(settings_set_fraction(NULL, "unit_weight_water", 1, 1),
               class = "ricemath_geotech_error")
})
