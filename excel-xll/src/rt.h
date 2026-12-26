/* The runtime of the add-in: neutral argument and result types, and the settings of the library. */
#ifndef XLL_RT_H
#define XLL_RT_H

#include <stddef.h>
#include <stdint.h>

#include "ricemath_geotech.h"

#define XL_OK 0
#define XL_VALUE 15 /* #VALUE! */
#define XL_NUM 36   /* #NUM! */

enum { XA_MISSING = 0, XA_NUM = 1, XA_STR = 2, XA_RANGE = 3, XA_BAD = 4 };

typedef struct {
    int kind;
    double num;
    const char *str; /* a text with a final zero byte */
    size_t len;
    int rows, cols;
    const double *data; /* the cells of a range, row by row */
} xarg;

typedef struct {
    int is_str; /* 0 number, 1 text, 2 empty */
    double num;
    char *str;
} xcell;

typedef struct {
    int rows, cols;
    xcell *cells;
} xret;

typedef int (*xl_core_fn)(const xarg *a, int na, xret *r);

typedef struct {
    const char *c_name;  /* the name of the C function */
    const char *ws_name; /* the worksheet name, without the namespace */
    const char *kinds;   /* one letter per argument: n number, i integer, s text, r range, t table, o settings text */
    int min_args, max_args;
    xl_core_fn core;
    const char *bad_text; /* a text that no function of the library accepts here */
} xl_udf;

extern const xl_udf xl_udfs[];
extern const int xl_udf_count;

/* arguments */
int rt_num(const xarg *a, double *out);
int rt_int(const xarg *a, int32_t *out);
int rt_str(const xarg *a, const char **s, size_t *len);
int rt_range(const xarg *a, const double **p, size_t *n);
int rt_table(const xarg *a, size_t fields, const double **p, size_t *n);
/* settings: the default of the add-in, or a copy of it with the text `a` applied */
int rt_settings_arg(const xarg *a, void **settings, void **owned);
void rt_settings_free(void *owned);
void *rt_settings_global(void);

/* results */
void rt_ret_init(xret *r);
void rt_ret_free(xret *r);
int rt_ret_alloc(xret *r, int rows, int cols);
void rt_set_num(xret *r, int index, double v);
void rt_set_str(xret *r, int index, const char *s);
int rt_ret_num(xret *r, double v);
int rt_ret_text(xret *r, const char *s);
int rt_map(int32_t status, const rm_geotech_detail *d);
int rt_ret_text_buf(xret *r, int32_t (*call)(void *ctx, char *buf, size_t cap, size_t *needed, rm_geotech_detail *d), void *ctx);

/* the detail of the last error, for the worksheet function LAST_ERROR and for tests */
extern rm_geotech_detail rt_last_detail;
const char *rt_cfg_kind_name(int32_t kind);

/* the hand-written settings forms */
int core_settings_from_file(const xarg *a, int na, xret *r);
int core_settings_from_env(const xarg *a, int na, xret *r);
int core_settings_describe(const xarg *a, int na, xret *r);
int core_last_error(const xarg *a, int na, xret *r);

#endif
