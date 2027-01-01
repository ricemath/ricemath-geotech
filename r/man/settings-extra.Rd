\name{settings-extra}
\alias{settings_set_fraction}
\alias{settings_validate}
\alias{settings_fingerprint}
\title{Exact fractions, validation and identification of settings}
\description{These operations call the settings API of the C library.}
\usage{
settings_set_fraction(x, key, num, den)
settings_validate(x = settings(default = TRUE))
settings_fingerprint(x = settings(default = TRUE))
}
\arguments{
\item{x}{A settings object. Validation and fingerprinting default to the package default.}
\item{key}{One settings key.}
\item{num, den}{Numeric scalar integers of absolute value at most \code{2^53}.
The denominator must be positive. The ratio must be in the range of the setting.}
}
\value{\code{settings_set_fraction} returns a changed copy with zero standard deviation;
the original object and package default stay unchanged. \code{settings_validate} returns
invisible \code{TRUE}. Invalid settings or arguments signal a \code{ricemath_geotech_error}.
\code{settings_fingerprint} returns 16 lowercase hexadecimal digits, preserving every bit
of the C library's 64-bit FNV-1a fingerprint of the config text. It is not a security hash.}
