/* Additional settings operations over the C boundary. */
#include <inttypes.h>
#include <stdio.h>
#include <string.h>
#include "adapters.h"

SEXP rmg_settings_set_fraction(SEXP raw, SEXP key, SEXP num, SEXP den) {
    SEXP copy = PROTECT(Rf_duplicate(raw));
    const char *k = CHAR(STRING_ELT(key, 0));
    rm_geotech_detail d;
    memset(&d, 0, sizeof d);
    /* The R wrapper checks integer values within the exact f64 integer range. */
    int st = rm_geotech_settings_set_fraction(block_ptr(copy), k, strlen(k),
                                             (int64_t)Rf_asReal(num), (int64_t)Rf_asReal(den), &d);
    SEXP r = PROTECT(Rf_allocVector(VECSXP, 2));
    SET_VECTOR_ELT(r, 0, st == 0 ? copy : raw);
    SET_VECTOR_ELT(r, 1, st == 0 ? R_NilValue : detail_list(st, &d));
    UNPROTECT(2);
    return r;
}

SEXP rmg_settings_validate(SEXP raw) {
    rm_geotech_detail d;
    memset(&d, 0, sizeof d);
    int st = rm_geotech_settings_validate(block_ptr(raw), &d);
    return st == 0 ? R_NilValue : detail_list(st, &d);
}

SEXP rmg_settings_fingerprint(SEXP raw) {
    uint64_t fingerprint = 0;
    rm_geotech_detail d;
    memset(&d, 0, sizeof d);
    int st = rm_geotech_settings_fingerprint(block_ptr(raw), &fingerprint, &d);
    if (st != 0) return detail_list(st, &d);
    char text[17];
    snprintf(text, sizeof text, "%016" PRIx64, fingerprint);
    return Rf_mkString(text);
}
