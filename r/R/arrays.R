# Hand-written functions with arrays, texts, choices and records. They check the inputs, call the C library
# through `.Call(rmg_arrays, ...)` and name the numbers of the result. No formula is here.

.is_num1 <- function(v, name) {
  if (!(is.numeric(v) || is.logical(v)) || length(v) != 1L) {
    stop(ricemath_geotech_error("BadType", name, "one number is needed"))
  }
  as.double(v)
}

.is_arr <- function(v, name) {
  if (!(is.numeric(v) || is.logical(v))) {
    stop(ricemath_geotech_error("BadType", name, "a numeric vector is needed"))
  }
  as.double(v)
}

# The arrays of one call: the same length, at least one element.
.columns <- function(fn, ...) {
  cols <- list(...)
  cols <- Map(.is_arr, cols, names(cols))
  n <- length(cols[[1L]])
  for (a in names(cols)[-1L]) {
    if (length(cols[[a]]) != n) {
      stop(ricemath_geotech_error("Length", a, paste0("length differs from ", names(cols)[1L])))
    }
  }
  if (n == 0L) {
    stop(ricemath_geotech_error("OutOfRange", names(cols)[1L], "an array with at least one element is needed"))
  }
  unname(cols)
}

.settings_of <- function(settings) {
  s <- if (is.null(settings)) .state$default else settings
  if (!inherits(s, "ricemath_geotech_settings")) {
    stop(ricemath_geotech_error("BadType", "settings", "a settings object is needed"))
  }
  s
}

.arrays_call <- function(name, settings, num = numeric(0), arr = list(), ints = integer(0), txt = NULL) {
  r <- .Call(rmg_arrays, name, .settings_of(settings)$block, num, arr, as.integer(ints), txt)
  if (!is.null(r$error)) .raise(r$error)
  r
}

.record <- function(r, fields) {
  out <- as.list(r$out)
  names(out) <- fields
  out
}

#' Functions with arrays, slices, texts and records
#'
#' A list of layers or slices is one numeric vector for each column; the vectors have the same length and at
#' least one element, or the call signals a condition of class \code{ricemath_geotech_error} (kind
#' \code{Length} or \code{OutOfRange}). A choice is a text. A function with several results gives a named list.
#' @param thickness,k,unit_weight,water_depth,z Layers: thickness (m), permeability (m/s), unit weight (N/m3), depth of the water table (m), depth (m).
#' @param settings A settings object or NULL.
#' @return A named list of numbers, a number, or (for a Terzaghi call with \code{std_dev}) an uncertain result.
#' @name arrays
NULL

#' @rdname arrays
#' @export
layered_vertical_stress <- function(thickness, unit_weight, water_depth, z, settings = NULL) {
  a <- .columns("layered_vertical_stress", thickness = thickness, unit_weight = unit_weight)
  r <- .arrays_call("layered_vertical_stress", settings,
                    c(.is_num1(water_depth, "water_depth"), .is_num1(z, "z")), a)
  .record(r, c("total", "pore", "effective"))
}

#' @rdname arrays
#' @export
equivalent_permeability <- function(thickness, k) {
  a <- .columns("equivalent_permeability", thickness = thickness, k = k)
  .record(.arrays_call("equivalent_permeability", NULL, arr = a), c("along", "across"))
}

#' @rdname arrays
#' @export
rankine_lateral_force <- function(k, gamma, h, c, surcharge, active) {
  num <- c(.is_num1(k, "k"), .is_num1(gamma, "gamma"), .is_num1(h, "h"), .is_num1(c, "c"),
           .is_num1(surcharge, "surcharge"))
  r <- .arrays_call("rankine_lateral_force", NULL, num, ints = as.integer(isTRUE(as.logical(active)) || identical(active, 1)))
  .record(r, c("top_pressure", "bottom_pressure", "force_kept", "arm_kept", "force_cut", "arm_cut"))
}

#' @rdname arrays
#' @export
retaining_wall_stability <- function(vertical, horizontal, arm_x, arm_y, b, base_friction, adhesion, passive) {
  a <- .columns("retaining_wall_stability", vertical = vertical, horizontal = horizontal, arm_x = arm_x,
                arm_y = arm_y)
  num <- c(.is_num1(b, "b"), .is_num1(base_friction, "base_friction"), .is_num1(adhesion, "adhesion"),
           .is_num1(passive, "passive"))
  r <- .arrays_call("retaining_wall_stability", NULL, num, a)
  .record(r, c("vertical", "horizontal", "resisting_moment", "overturning_moment", "overturning", "sliding",
               "eccentricity", "q_max", "q_min"))
}

#' @rdname arrays
#' @param shape One of "continuous", "square", "circular".
#' @param local_shear TRUE for local shear.
#' @param calibration NULL or the key of a table (for example "ufc_table_5_2").
#' @param std_dev NULL, or a numeric vector (or list) with one standard deviation for each of c, q, gamma, b, phi.
#' @param correlation NULL or a 5 by 5 matrix.
#' @export
terzaghi_bearing_capacity <- function(c, q, gamma, b, phi, shape = "continuous", local_shear = FALSE,
                                      settings = NULL, calibration = NULL, std_dev = NULL, correlation = NULL) {
  nm <- c("c", "q", "gamma", "b", "phi")
  num <- unname(c(.is_num1(c, "c"), .is_num1(q, "q"), .is_num1(gamma, "gamma"), .is_num1(b, "b"),
                  .is_num1(phi, "phi")))
  shapes <- c(continuous = 0L, square = 1L, circular = 2L)
  if (!is.character(shape) || length(shape) != 1L || !(shape %in% names(shapes))) {
    stop(ricemath_geotech_error("BadIndex", "shape", "continuous, square or circular"))
  }
  ints <- c(shapes[[shape]], as.integer(isTRUE(local_shear)))
  if (!is.null(std_dev) || !is.null(correlation)) {
    if (!is.null(calibration)) {
      stop(ricemath_geotech_error("Unavailable", "calibration", "a calibration set has no uncertain form"))
    }
    sd <- if (is.null(std_dev)) rep(0, 5L) else as.double(unlist(std_dev))
    if (length(sd) != 5L) {
      stop(ricemath_geotech_error("Length", "std_dev", "one standard deviation for each input is needed"))
    }
    corr <- numeric(0)
    if (!is.null(correlation)) {
      if (!is.matrix(correlation) || !all(dim(correlation) == 5L)) {
        stop(ricemath_geotech_error("BadCorrelation", "correlation", "a 5 by 5 matrix is needed"))
      }
      corr <- as.double(t(correlation))
    }
    r <- .arrays_call("terzaghi_bearing_capacity_propagate", settings, num, list(sd, corr), ints)
    kinds <- c("", "near_limit", "outside_calibration")
    wk <- as.integer(r$out[3L])
    warning <- if (wk == 0L) NA_character_ else if (nzchar(r$warning_input)) paste0(kinds[wk + 1L], ": ", r$warning_input) else kinds[wk + 1L]
    return(structure(list(value = r$out[1L], std_dev = r$out[2L], warning = warning, gradient = r$out[4:8]),
                     class = "ricemath_uncertain"))
  }
  txt <- if (is.null(calibration)) NULL else enc2utf8(as.character(calibration))
  r <- .arrays_call("terzaghi_bearing_capacity", settings, num, ints = ints, txt = txt)
  .record(r, c("q_ult", "term_c", "term_q", "term_g", "nc", "nq", "ng", "pc", "pq", "pg"))
}

.slices <- function(weight, width, alpha, u, c, phi) {
  .columns("slices", weight = weight, width = width, alpha = alpha, u = u, c = c, phi = phi)
}

#' @rdname arrays
#' @param weight,width,alpha,u,c,phi The columns of the slices: weight (N/m), width (m), base angle (rad), pore pressure (Pa), cohesion (Pa), friction angle (rad).
#' @export
fellenius_slices <- function(weight, width, alpha, u, c, phi) {
  .arrays_call("fellenius_slices", NULL, arr = .slices(weight, width, alpha, u, c, phi))$out[[1L]]
}

#' @rdname arrays
#' @param max_iterations,tolerance Limit and tolerance of the Bishop iteration.
#' @export
bishop_simplified_slices <- function(weight, width, alpha, u, c, phi, max_iterations = 50L, tolerance = 1e-9) {
  r <- .arrays_call("bishop_simplified_slices", NULL, .is_num1(tolerance, "tolerance"),
                    .slices(weight, width, alpha, u, c, phi), as.integer(.is_num1(max_iterations, "max_iterations")))
  out <- .record(r, c("factor", "iterations", "converged", "low_m_a"))
  out$iterations <- as.integer(out$iterations)
  out$converged <- out$converged != 0
  out$low_m_a <- out$low_m_a != 0
  out
}

#' @rdname arrays
#' @param height,beta,xc,yc,radius,x_left,x_right,gamma,ru Slope and circle (m, rad, N/m3); ru is the pore pressure ratio.
#' @param n The number of slices.
#' @export
circle_slices <- function(height, beta, xc, yc, radius, x_left, x_right, gamma, c, phi, ru, n) {
  nms <- c("height", "beta", "xc", "yc", "radius", "x_left", "x_right", "gamma", "c", "phi", "ru")
  vals <- list(height, beta, xc, yc, radius, x_left, x_right, gamma, c, phi, ru)
  num <- unname(vapply(seq_along(vals), function(i) .is_num1(vals[[i]], nms[i]), 0))
  cnt <- .is_num1(n, "n")
  if (cnt < 1 || cnt != floor(cnt)) stop(ricemath_geotech_error("OutOfRange", "n", "at least one slice is needed"))
  r <- .arrays_call("circle_slices", NULL, num, ints = as.integer(cnt))
  m <- matrix(r$out, nrow = 6L)
  out <- lapply(seq_len(6L), function(i) m[i, ])
  names(out) <- c("weight", "width", "alpha", "u", "c", "phi")
  out
}

#' @rdname arrays
#' @param side Side resistances (N).
#' @param tip Tip resistance (N).
#' @export
pile_total_capacity <- function(side, tip) {
  a <- .columns("pile_total_capacity", side = side)
  .arrays_call("pile_total_capacity", NULL, .is_num1(tip, "tip"), a)$out[[1L]]
}

#' @rdname arrays
#' @param m Moment magnitude.
#' @param set_key The key of the exponent set: "nceer_msf_lower" or "nceer_msf_upper".
#' @export
magnitude_scaling_factor_set <- function(m, set_key) {
  if (!is.character(set_key) || length(set_key) != 1L || is.na(set_key)) {
    stop(ricemath_geotech_error("BadType", "set_key", "a text is needed"))
  }
  .arrays_call("magnitude_scaling_factor_set", NULL, .is_num1(m, "m"), txt = enc2utf8(set_key))$out[[1L]]
}
