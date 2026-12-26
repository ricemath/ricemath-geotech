/* The functions with arrays, a text or a record. They only pass the inputs to the C library: no formula is here.
   The R code (R/arrays.R) checks the types and the lengths and gives the names to the numbers. */
#include <R.h>
#include <Rinternals.h>
#include <string.h>
#include <stdint.h>
#include "adapters.h"

static SEXP failure(int st, const rm_geotech_detail *d) {
    SEXP det = PROTECT(detail_list(st, d));
    SEXP r = PROTECT(Rf_allocVector(VECSXP, 1));
    SET_VECTOR_ELT(r, 0, det);
    SEXP names = PROTECT(Rf_mkString("error"));
    Rf_setAttrib(r, R_NamesSymbol, names);
    UNPROTECT(3);
    return r;
}

static SEXP numbers(const double *v, int n) {
    SEXP r = PROTECT(Rf_allocVector(REALSXP, n));
    memcpy(REAL(r), v, sizeof(double) * (size_t)n);
    UNPROTECT(1);
    return r;
}

/* The columns of the list `arr` (from index `from`, `count` columns of n numbers) as rows of doubles. */
static double *interleave(SEXP arr, int count, size_t n) {
    double *rows = (double *)R_alloc(n * (size_t)count + 1, sizeof(double));
    for (int j = 0; j < count; j++) {
        const double *c = REAL(VECTOR_ELT(arr, j));
        for (size_t i = 0; i < n; i++) rows[i * (size_t)count + (size_t)j] = c[i];
    }
    return rows;
}

/* name: the function; raw: the settings block; num: numbers; arr: list of numeric vectors;
   ints: integers; txt: a text or NULL. Returns list(out = numeric vector) or list(error = detail). */
SEXP rmg_arrays(SEXP name, SEXP raw, SEXP num, SEXP arr, SEXP ints, SEXP txt) {
    const char *nm = CHAR(STRING_ELT(name, 0));
    const void *s = block_ptr(raw);
    const double *x = REAL(num);
    const int *k = INTEGER(ints);
    size_t n = Rf_length(arr) > 0 ? (size_t)XLENGTH(VECTOR_ELT(arr, 0)) : 0;
    const char *key = Rf_isNull(txt) ? NULL : CHAR(STRING_ELT(txt, 0));
    size_t klen = key ? strlen(key) : 0;
    rm_geotech_detail d;
    double o[64];
    int st;
    memset(&d, 0, sizeof d);
    memset(o, 0, sizeof o);
    SEXP res;
    int nout = 1;
    if (strcmp(nm, "layered_vertical_stress") == 0) {
        rm_geotech_stress_profile r;
        st = rm_geotech_layered_vertical_stress_with(s, REAL(VECTOR_ELT(arr, 0)), REAL(VECTOR_ELT(arr, 1)), n, x[0], x[1], &r, &d);
        o[0] = r.total; o[1] = r.pore; o[2] = r.effective; nout = 3;
    } else if (strcmp(nm, "equivalent_permeability") == 0) {
        rm_geotech_equivalent_permeability_result r;
        st = rm_geotech_equivalent_permeability(REAL(VECTOR_ELT(arr, 0)), REAL(VECTOR_ELT(arr, 1)), n, &r, &d);
        o[0] = r.along; o[1] = r.across; nout = 2;
    } else if (strcmp(nm, "rankine_lateral_force") == 0) {
        rm_geotech_lateral_force r;
        st = rm_geotech_rankine_lateral_force(x[0], x[1], x[2], x[3], x[4], k[0], &r, &d);
        o[0] = r.top_pressure; o[1] = r.bottom_pressure; o[2] = r.force_kept;
        o[3] = r.has_arm_kept ? r.arm_kept : NA_REAL; o[4] = r.force_cut;
        o[5] = r.has_arm_cut ? r.arm_cut : NA_REAL; nout = 6;
    } else if (strcmp(nm, "retaining_wall_stability") == 0) {
        rm_geotech_wall_stability r;
        double *rows = interleave(arr, 4, n);
        st = rm_geotech_retaining_wall_stability((const rm_geotech_wall_force *)rows, n, x[0], x[1], x[2], x[3], &r, &d);
        o[0] = r.vertical; o[1] = r.horizontal; o[2] = r.resisting_moment; o[3] = r.overturning_moment;
        o[4] = r.overturning; o[5] = r.sliding; o[6] = r.eccentricity; o[7] = r.q_max; o[8] = r.q_min; nout = 9;
    } else if (strcmp(nm, "terzaghi_bearing_capacity") == 0) {
        rm_geotech_bearing r;
        if (key) st = rm_geotech_terzaghi_bearing_capacity_table(s, key, klen, x[0], x[1], x[2], x[3], x[4], k[0], k[1], &r, &d);
        else st = rm_geotech_terzaghi_bearing_capacity_with(s, x[0], x[1], x[2], x[3], x[4], k[0], k[1], &r, &d);
        o[0] = r.q_ult; o[1] = r.term_c; o[2] = r.term_q; o[3] = r.term_g; o[4] = r.nc;
        o[5] = r.nq; o[6] = r.ng; o[7] = r.pc; o[8] = r.pq; o[9] = r.pg; nout = 10;
    } else if (strcmp(nm, "terzaghi_bearing_capacity_propagate") == 0) {
        /* arr: std_dev (5), correlation (25 or empty). Output: value, std_dev, warning kind, gradient (5). */
        rm_geotech_uncertain r;
        double grad[5];
        const double *corr = XLENGTH(VECTOR_ELT(arr, 1)) == 25 ? REAL(VECTOR_ELT(arr, 1)) : NULL;
        st = rm_geotech_terzaghi_bearing_capacity_propagate(s, x, REAL(VECTOR_ELT(arr, 0)), corr, k[0], k[1], &r, grad, &d);
        o[0] = r.value; o[1] = r.std_dev; o[2] = r.warning_kind;
        for (int i = 0; i < 5; i++) o[3 + i] = grad[i];
        nout = 8;
        if (st == 0) {
            SEXP out = PROTECT(numbers(o, nout));
            SEXP w = PROTECT(Rf_mkString(r.warning_input));
            SEXP l = PROTECT(Rf_allocVector(VECSXP, 2));
            SET_VECTOR_ELT(l, 0, out);
            SET_VECTOR_ELT(l, 1, w);
            SEXP names = PROTECT(Rf_allocVector(STRSXP, 2));
            SET_STRING_ELT(names, 0, Rf_mkChar("out"));
            SET_STRING_ELT(names, 1, Rf_mkChar("warning_input"));
            Rf_setAttrib(l, R_NamesSymbol, names);
            UNPROTECT(4);
            return l;
        }
    } else if (strcmp(nm, "fellenius_slices") == 0) {
        double *rows = interleave(arr, 6, n);
        st = rm_geotech_fellenius_slices((const rm_geotech_slice *)rows, n, &o[0], &d);
    } else if (strcmp(nm, "bishop_simplified_slices") == 0) {
        rm_geotech_bishop_outcome r;
        double *rows = interleave(arr, 6, n);
        st = rm_geotech_bishop_simplified_slices((const rm_geotech_slice *)rows, n, (uint32_t)k[0], x[0], &r, &d);
        o[0] = r.factor; o[1] = r.iterations; o[2] = r.converged; o[3] = r.low_m_a; nout = 4;
    } else if (strcmp(nm, "circle_slices") == 0) {
        size_t cnt = (size_t)k[0];
        double *rows = (double *)R_alloc(cnt * 6 + 1, sizeof(double));
        st = rm_geotech_circle_slices(x[0], x[1], x[2], x[3], x[4], x[5], x[6], x[7], x[8], x[9], x[10], (rm_geotech_slice *)rows, cnt, &d);
        if (st != 0) return failure(st, &d);
        res = PROTECT(Rf_allocVector(REALSXP, (R_xlen_t)(cnt * 6)));
        memcpy(REAL(res), rows, sizeof(double) * cnt * 6);
        SEXP l = PROTECT(Rf_allocVector(VECSXP, 1));
        SET_VECTOR_ELT(l, 0, res);
        SEXP names = PROTECT(Rf_mkString("out"));
        Rf_setAttrib(l, R_NamesSymbol, names);
        UNPROTECT(3);
        return l;
    } else if (strcmp(nm, "pile_total_capacity") == 0) {
        st = rm_geotech_pile_total_capacity(REAL(VECTOR_ELT(arr, 0)), n, x[0], &o[0], &d);
    } else if (strcmp(nm, "magnitude_scaling_factor_set") == 0) {
        st = rm_geotech_magnitude_scaling_factor_set(x[0], key ? key : "", klen, &o[0], &d);
    } else {
        Rf_error("no function %s", nm);
    }
    if (st != 0) return failure(st, &d);
    SEXP out = PROTECT(numbers(o, nout));
    SEXP l = PROTECT(Rf_allocVector(VECSXP, 1));
    SET_VECTOR_ELT(l, 0, out);
    SEXP names = PROTECT(Rf_mkString("out"));
    Rf_setAttrib(l, R_NamesSymbol, names);
    UNPROTECT(3);
    return l;
}
