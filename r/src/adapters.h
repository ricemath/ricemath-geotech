#ifndef RMG_ADAPTERS_H
#define RMG_ADAPTERS_H
#include <Rinternals.h>
#include "ricemath_geotech.h"
#define RMG_MAX_ARGS 16
#define RMG_MAX_OUT 16
typedef struct {
    const char *name;
    int nargs, nout;
    const char *const *argn;
    const char *const *outn;
    int (*plain)(const void *, const double *, double *, rm_geotech_detail *);
    int (*unc)(const void *, const double *, const double *, double *, char *, rm_geotech_detail *);
} rmg_entry;
extern const rmg_entry rmg_table[];
void *block_ptr(SEXP raw);
SEXP detail_list(int st, const rm_geotech_detail *d);
#endif
