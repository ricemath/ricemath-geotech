\name{arrays}
\alias{arrays}
\alias{layered_vertical_stress}
\alias{equivalent_permeability}
\alias{rankine_lateral_force}
\alias{retaining_wall_stability}
\alias{terzaghi_bearing_capacity}
\alias{fellenius_slices}
\alias{bishop_simplified_slices}
\alias{circle_slices}
\alias{pile_total_capacity}
\alias{magnitude_scaling_factor_set}
\title{Functions with arrays, slices, texts and records}
\description{A list of layers or slices is one numeric vector for each column. The vectors have the same length and
at least one element; if not, the call signals a condition of class \code{ricemath_geotech_error} (kind
\code{Length} or \code{OutOfRange}). A choice is a text. A function with several results gives a named list.
Units are SI (m, N, Pa, rad).}
\usage{
layered_vertical_stress(thickness, unit_weight, water_depth, z, settings = NULL)
equivalent_permeability(thickness, k)
rankine_lateral_force(k, gamma, h, c, surcharge, active)
retaining_wall_stability(vertical, horizontal, arm_x, arm_y, b, base_friction, adhesion, passive)
terzaghi_bearing_capacity(c, q, gamma, b, phi, shape = "continuous", local_shear = FALSE,
  settings = NULL, calibration = NULL, std_dev = NULL, correlation = NULL)
fellenius_slices(weight, width, alpha, u, c, phi)
bishop_simplified_slices(weight, width, alpha, u, c, phi, max_iterations = 50L, tolerance = 1e-9)
circle_slices(height, beta, xc, yc, radius, x_left, x_right, gamma, c, phi, ru, n)
pile_total_capacity(side, tip)
magnitude_scaling_factor_set(m, set_key)
}
\arguments{
\item{thickness, k}{Layer thickness (m) and permeability (m/s), one value for each layer.}
\item{unit_weight, gamma}{Unit weight (N/m3).}
\item{water_depth, z, h, b}{Depths and lengths (m).}
\item{c, q, surcharge, u, passive, adhesion}{Cohesion, surcharge, pore pressure, passive force or adhesion (Pa, or N/m for forces).}
\item{phi, beta, alpha, base_friction}{Angles (rad).}
\item{active}{TRUE for the active state, FALSE for the passive state.}
\item{vertical, horizontal, arm_x, arm_y}{Forces on a wall (N/m) and their arms (m), one value for each force.}
\item{weight, width}{Slice weight (N/m) and width (m), one value for each slice.}
\item{shape}{"continuous", "square" or "circular".}
\item{local_shear}{TRUE for local shear.}
\item{calibration}{NULL or the key of a table, for example "ufc_table_5_2".}
\item{std_dev, correlation}{NULL, or five standard deviations (for c, q, gamma, b, phi) and a 5 by 5 matrix; they give an uncertain result.}
\item{max_iterations, tolerance}{Limit and tolerance of the Bishop iteration.}
\item{height, xc, yc, radius, x_left, x_right, ru, n}{Slope and circle (m), pore pressure ratio, number of slices.}
\item{side, tip}{Side resistances and tip resistance (N).}
\item{m, set_key}{Moment magnitude and the key of the exponent set ("nceer_msf_lower" or "nceer_msf_upper").}
\item{settings}{A settings object or NULL.}
}
\value{A named list of numbers, a number, or an uncertain result.}
\examples{
s <- circle_slices(5, 0.5, 2, 8, 8, -2, 6, 18000, 5000, 0.5, 0, 6)
fellenius_slices(s$weight, s$width, s$alpha, s$u, s$c, s$phi)
}
