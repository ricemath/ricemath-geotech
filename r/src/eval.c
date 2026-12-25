/* The .Call entry points: settings blocks and the evaluation of the generated adapters. */
#include <R.h>
#include <Rinternals.h>
#include <string.h>
#include <stdint.h>
#include "adapters.h"

static void *block_ptr(SEXP raw) {
    uintptr_t a = (uintptr_t)RAW(raw), al = (uintptr_t)rm_geotech_settings_align();
    return (void *)((a + al - 1) / al * al);
}

static SEXP detail_list(int st, const rm_geotech_detail *d) {
    const char *nm[] = {"status", "kind", "argument", "reason", "line", ""};
    SEXP r = PROTECT(Rf_mkNamed(VECSXP, nm));
    SET_VECTOR_ELT(r, 0, Rf_ScalarInteger(st));
    SET_VECTOR_ELT(r, 1, Rf_ScalarInteger(d->kind));
    SET_VECTOR_ELT(r, 2, Rf_mkString(d->argument));
    SET_VECTOR_ELT(r, 3, Rf_mkString(d->reason));
    SET_VECTOR_ELT(r, 4, Rf_ScalarInteger((int)d->line));
    UNPROTECT(1);
    return r;
}

SEXP rmg_settings_new(void) {
    size_t n = rm_geotech_settings_size() + rm_geotech_settings_align();
    SEXP raw = PROTECT(Rf_allocVector(RAWSXP, (R_xlen_t)n));
    memset(RAW(raw), 0, n);
    rm_geotech_detail d;
    memset(&d, 0, sizeof d);
    rm_geotech_settings_default(block_ptr(raw), &d);
    UNPROTECT(1);
    return raw;
}

/* Apply text to a copy of the block. kind: 0 yaml, 1 env text, 2 env variable (a = name, b = value).
   Returns list(block, applied, error) where error is NULL or a detail list. */
SEXP rmg_settings_apply(SEXP raw, SEXP kind, SEXP a, SEXP b) {
    SEXP copy = PROTECT(Rf_duplicate(raw));
    const char *ta = CHAR(STRING_ELT(a, 0)), *tb = Rf_isNull(b) ? "" : CHAR(STRING_ELT(b, 0));
    size_t la = strlen(ta), lb = strlen(tb), applied = 0;
    int32_t used = 0, k = Rf_asInteger(kind), st;
    rm_geotech_detail d;
    memset(&d, 0, sizeof d);
    void *p = block_ptr(copy);
    if (k == 0) st = rm_geotech_settings_apply_yaml(p, ta, la, &applied, &d);
    else if (k == 1) st = rm_geotech_settings_apply_env_text(p, ta, la, &applied, &d);
    else { st = rm_geotech_settings_apply_env_var(p, ta, la, tb, lb, &used, &d); applied = (size_t)used; }
    SEXP r = PROTECT(Rf_allocVector(VECSXP, 3));
    SET_VECTOR_ELT(r, 0, st == 0 ? copy : raw);
    SET_VECTOR_ELT(r, 1, Rf_ScalarInteger((int)applied));
    SET_VECTOR_ELT(r, 2, st == 0 ? R_NilValue : detail_list(st, &d));
    UNPROTECT(2);
    return r;
}

SEXP rmg_settings_set(SEXP raw, SEXP key, SEXP value, SEXP sd, SEXP named) {
    SEXP copy = PROTECT(Rf_duplicate(raw));
    const char *k = CHAR(STRING_ELT(key, 0));
    rm_geotech_detail d;
    memset(&d, 0, sizeof d);
    int st;
    if (Rf_asLogical(named)) {
        const char *v = CHAR(STRING_ELT(value, 0));
        st = rm_geotech_settings_set_named(block_ptr(copy), k, strlen(k), v, strlen(v), &d);
    } else {
        st = rm_geotech_settings_set(block_ptr(copy), k, strlen(k), Rf_asReal(value), Rf_asReal(sd), &d);
    }
    SEXP r = PROTECT(Rf_allocVector(VECSXP, 2));
    SET_VECTOR_ELT(r, 0, st == 0 ? copy : raw);
    SET_VECTOR_ELT(r, 1, st == 0 ? R_NilValue : detail_list(st, &d));
    UNPROTECT(2);
    return r;
}

SEXP rmg_settings_get(SEXP raw, SEXP key) {
    const char *k = CHAR(STRING_ELT(key, 0));
    rm_geotech_measured m;
    rm_geotech_detail d;
    memset(&d, 0, sizeof d);
    int st = rm_geotech_settings_get(block_ptr(raw), k, strlen(k), &m, &d);
    if (st != 0) return detail_list(st, &d);
    SEXP r = PROTECT(Rf_allocVector(REALSXP, 2));
    REAL(r)[0] = m.value;
    REAL(r)[1] = m.std_dev;
    UNPROTECT(1);
    return r;
}

SEXP rmg_settings_yaml(SEXP raw) {
    size_t need = 0;
    rm_geotech_detail d;
    memset(&d, 0, sizeof d);
    rm_geotech_settings_yaml(block_ptr(raw), NULL, 0, &need, &d);
    char *buf = R_alloc(need + 1, 1);
    int st = rm_geotech_settings_yaml(block_ptr(raw), buf, need, &need, &d);
    if (st != 0) return detail_list(st, &d);
    return Rf_mkString(buf);
}

/* The description: a character matrix with the columns key, unit, citation. */
SEXP rmg_settings_info(void) {
    size_t n = rm_geotech_settings_info_count();
    SEXP r = PROTECT(Rf_allocMatrix(STRSXP, (int)n, 3));
    for (size_t i = 0; i < n; i++)
        for (int f = 0; f < 3; f++) {
            char buf[512];
            size_t need = 0;
            rm_geotech_detail d;
            memset(&d, 0, sizeof d);
            buf[0] = 0;
            if (rm_geotech_settings_info(i, f, buf, sizeof buf, &need, NULL, &d) != 0) buf[0] = 0;
            SET_STRING_ELT(r, (R_xlen_t)(i + (size_t)f * n), Rf_mkChar(buf));
        }
    UNPROTECT(1);
    return r;
}

/* Evaluate one function for n rows (the inputs are recycled). sds is NULL or a list.
   Returns list(error = detail + index) or list(out = list of numeric vectors, warning = character). */
SEXP rmg_eval(SEXP name, SEXP raw, SEXP args, SEXP sds) {
    const char *nm = CHAR(STRING_ELT(name, 0));
    const rmg_entry *e = rmg_table;
    while (e->name && strcmp(e->name, nm) != 0) e++;
    if (!e->name) Rf_error("no function %s", nm);
    int unc = !Rf_isNull(sds);
    if (unc && !e->unc) Rf_error("%s has no uncertain form", nm);
    R_xlen_t n = 0;
    int zero = 0;
    for (int j = 0; j < e->nargs; j++) {
        R_xlen_t l = XLENGTH(VECTOR_ELT(args, j));
        if (unc && XLENGTH(VECTOR_ELT(sds, j)) > l) l = XLENGTH(VECTOR_ELT(sds, j));
        if (VECTOR_ELT(args, j) == R_NilValue || XLENGTH(VECTOR_ELT(args, j)) == 0) zero = 1;
        if (l > n) n = l;
    }
    if (zero) n = 0;
    int nout = unc ? 2 : e->nout;
    SEXP out = PROTECT(Rf_allocVector(VECSXP, nout));
    for (int k = 0; k < nout; k++) SET_VECTOR_ELT(out, k, Rf_allocVector(REALSXP, n));
    SEXP warn = PROTECT(Rf_allocVector(STRSXP, unc ? n : 0));
    const void *s = block_ptr(raw);
    for (R_xlen_t i = 0; i < n; i++) {
        double v[RMG_MAX_ARGS], sd[RMG_MAX_ARGS], o[RMG_MAX_OUT];
        char wi[32];
        rm_geotech_detail d;
        memset(&d, 0, sizeof d);
        memset(o, 0, sizeof o);
        memset(wi, 0, sizeof wi);
        for (int j = 0; j < e->nargs; j++) {
            SEXP a = VECTOR_ELT(args, j);
            v[j] = REAL(a)[i % XLENGTH(a)];
            if (unc) { SEXP b = VECTOR_ELT(sds, j); sd[j] = REAL(b)[i % XLENGTH(b)]; }
        }
        int st = unc ? e->unc(s, v, sd, o, wi, &d) : e->plain(s, v, o, &d);
        if (st != 0) {
            SEXP det = PROTECT(detail_list(st, &d));
            SEXP r = PROTECT(Rf_allocVector(VECSXP, 2));
            SET_VECTOR_ELT(r, 0, det);
            SET_VECTOR_ELT(r, 1, Rf_ScalarInteger((int)(i + 1)));
            SEXP names = PROTECT(Rf_allocVector(STRSXP, 2));
            SET_STRING_ELT(names, 0, Rf_mkChar("error"));
            SET_STRING_ELT(names, 1, Rf_mkChar("index"));
            Rf_setAttrib(r, R_NamesSymbol, names);
            UNPROTECT(5);
            return r;
        }
        for (int k = 0; k < nout; k++) REAL(VECTOR_ELT(out, k))[i] = o[k];
        if (unc) {
            const char *kinds[] = {NA_STRING == NULL ? "" : "", "near_limit", "outside_calibration"};
            int wk = (int)o[2];
            if (wk == 0) SET_STRING_ELT(warn, i, NA_STRING);
            else SET_STRING_ELT(warn, i, Rf_mkChar(wk >= 1 && wk <= 2 ? kinds[wk] : "unknown"));
            if (wk != 0 && wi[0]) {
                char t[96];
                snprintf(t, sizeof t, "%s: %s", kinds[wk >= 1 && wk <= 2 ? wk : 1], wi);
                SET_STRING_ELT(warn, i, Rf_mkChar(t));
            }
        }
    }
    SEXP names = PROTECT(Rf_allocVector(STRSXP, nout));
    for (int k = 0; k < nout; k++) SET_STRING_ELT(names, k, Rf_mkChar(unc ? (k == 0 ? "value" : "std_dev") : e->outn[k]));
    Rf_setAttrib(out, R_NamesSymbol, names);
    SEXP r = PROTECT(Rf_allocVector(VECSXP, 2));
    SET_VECTOR_ELT(r, 0, out);
    SET_VECTOR_ELT(r, 1, warn);
    UNPROTECT(4);
    return r;
}
