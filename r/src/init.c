#include <R.h>
#include <Rinternals.h>
#include <R_ext/Rdynload.h>

SEXP rmg_settings_new(void);
SEXP rmg_settings_apply(SEXP, SEXP, SEXP, SEXP);
SEXP rmg_settings_set(SEXP, SEXP, SEXP, SEXP, SEXP);
SEXP rmg_settings_get(SEXP, SEXP);
SEXP rmg_settings_set_fraction(SEXP, SEXP, SEXP, SEXP);
SEXP rmg_settings_validate(SEXP);
SEXP rmg_settings_fingerprint(SEXP);
SEXP rmg_settings_yaml(SEXP);
SEXP rmg_settings_info(void);
SEXP rmg_eval(SEXP, SEXP, SEXP, SEXP);
SEXP rmg_arrays(SEXP, SEXP, SEXP, SEXP, SEXP, SEXP);

static const R_CallMethodDef calls[] = {
    {"rmg_settings_new", (DL_FUNC)&rmg_settings_new, 0},
    {"rmg_settings_apply", (DL_FUNC)&rmg_settings_apply, 4},
    {"rmg_settings_set", (DL_FUNC)&rmg_settings_set, 5},
    {"rmg_settings_get", (DL_FUNC)&rmg_settings_get, 2},
    {"rmg_settings_yaml", (DL_FUNC)&rmg_settings_yaml, 1},
    {"rmg_settings_set_fraction", (DL_FUNC)&rmg_settings_set_fraction, 4},
    {"rmg_settings_validate", (DL_FUNC)&rmg_settings_validate, 1},
    {"rmg_settings_fingerprint", (DL_FUNC)&rmg_settings_fingerprint, 1},
    {"rmg_settings_info", (DL_FUNC)&rmg_settings_info, 0},
    {"rmg_eval", (DL_FUNC)&rmg_eval, 4},
    {"rmg_arrays", (DL_FUNC)&rmg_arrays, 6},
    {NULL, NULL, 0}};

void R_init_ricemathgeotech(DllInfo *dll) {
    R_registerRoutines(dll, NULL, calls, NULL, NULL);
    R_useDynamicSymbols(dll, FALSE);
}
