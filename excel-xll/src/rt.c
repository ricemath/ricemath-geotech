/* The runtime of the add-in. Hand-written. The config text is parsed by the C library only. */
#include "rt.h"

#include <math.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#if defined(_WIN32)
#define environ _environ
#else
extern char **environ;
#endif

rm_geotech_detail rt_last_detail;

static void *g_raw;
static void *g_settings;

static void *settings_new(void **raw)
{
    size_t size = rm_geotech_settings_size();
    size_t align = rm_geotech_settings_align();
    char *p = (char *)calloc(1, size + align);
    rm_geotech_detail d;
    if (p == NULL) {
        return NULL;
    }
    *raw = p;
    p = (char *)(((uintptr_t)p + align - 1) / align * align);
    if (rm_geotech_settings_default(p, &d) != RM_GEOTECH_OK) {
        free(*raw);
        *raw = NULL;
        return NULL;
    }
    return p;
}

void *rt_settings_global(void)
{
    if (g_settings == NULL) {
        g_settings = settings_new(&g_raw);
    }
    return g_settings;
}

int rt_settings_arg(const xarg *a, void **settings, void **owned)
{
    void *g = rt_settings_global();
    size_t applied = 0;
    *owned = NULL;
    *settings = g;
    if (g == NULL) {
        return 0;
    }
    if (a == NULL || a->kind == XA_MISSING || (a->kind == XA_STR && a->len == 0)) {
        return 1;
    }
    if (a->kind != XA_STR) {
        return 0;
    }
    {
        void *copy = settings_new(owned);
        if (copy == NULL) {
            return 0;
        }
        memcpy(copy, g, rm_geotech_settings_size());
        *settings = copy;
        if (rm_geotech_settings_apply_yaml(copy, a->str, a->len, &applied, &rt_last_detail) != RM_GEOTECH_OK) {
            rt_settings_free(*owned);
            *owned = NULL;
            return 0;
        }
    }
    return 1;
}

void rt_settings_free(void *owned)
{
    free(owned);
}

int rt_num(const xarg *a, double *out)
{
    if (a->kind != XA_NUM) {
        return 0;
    }
    *out = a->num;
    return 1;
}

int rt_int(const xarg *a, int32_t *out)
{
    if (a->kind != XA_NUM || !isfinite(a->num) || a->num != floor(a->num) || fabs(a->num) > 2147483647.0) {
        return 0;
    }
    *out = (int32_t)a->num;
    return 1;
}

int rt_str(const xarg *a, const char **s, size_t *len)
{
    if (a->kind != XA_STR) {
        return 0;
    }
    *s = a->str;
    *len = a->len;
    return 1;
}

int rt_range(const xarg *a, const double **p, size_t *n)
{
    if (a->kind == XA_NUM) {
        *p = &a->num;
        *n = 1;
        return 1;
    }
    if (a->kind != XA_RANGE) {
        return 0;
    }
    *p = a->data;
    *n = (size_t)a->rows * (size_t)a->cols;
    return 1;
}

int rt_table(const xarg *a, size_t fields, const double **p, size_t *n)
{
    if (a->kind != XA_RANGE || (size_t)a->cols != fields) {
        return 0;
    }
    *p = a->data;
    *n = (size_t)a->rows;
    return 1;
}

void rt_ret_init(xret *r)
{
    r->rows = r->cols = 0;
    r->cells = NULL;
}

void rt_ret_free(xret *r)
{
    int i;
    for (i = 0; r->cells != NULL && i < r->rows * r->cols; i++) {
        free(r->cells[i].str);
    }
    free(r->cells);
    rt_ret_init(r);
}

int rt_ret_alloc(xret *r, int rows, int cols)
{
    rt_ret_free(r);
    r->cells = (xcell *)calloc((size_t)rows * (size_t)cols, sizeof(xcell));
    if (r->cells == NULL) {
        return 0;
    }
    r->rows = rows;
    r->cols = cols;
    return 1;
}

void rt_set_num(xret *r, int index, double v)
{
    r->cells[index].is_str = 0;
    r->cells[index].num = v;
}

void rt_set_str(xret *r, int index, const char *s)
{
    size_t n = strlen(s);
    r->cells[index].is_str = n == 0 ? 2 : 1;
    r->cells[index].str = (char *)malloc(n + 1);
    if (r->cells[index].str != NULL) {
        memcpy(r->cells[index].str, s, n + 1);
    }
}

int rt_ret_num(xret *r, double v)
{
    if (!isfinite(v)) {
        return XL_NUM;
    }
    if (!rt_ret_alloc(r, 1, 1)) {
        return XL_VALUE;
    }
    rt_set_num(r, 0, v);
    return XL_OK;
}

int rt_ret_text(xret *r, const char *s)
{
    if (!rt_ret_alloc(r, 1, 1)) {
        return XL_VALUE;
    }
    rt_set_str(r, 0, s);
    return XL_OK;
}

int rt_map(int32_t status, const rm_geotech_detail *d)
{
    if (d != NULL) {
        rt_last_detail = *d;
    }
    switch (status) {
    case RM_GEOTECH_ERR_OUT_OF_RANGE:
    case RM_GEOTECH_ERR_NOT_FINITE:
    case RM_GEOTECH_ERR_BAD_STD_DEV:
    case RM_GEOTECH_ERR_BAD_CORRELATION:
    case RM_GEOTECH_ERR_CFG_OUT_OF_RANGE:
    case RM_GEOTECH_ERR_CFG_NEGATIVE_STD_DEV:
        return XL_NUM;
    default:
        return XL_VALUE;
    }
}

const char *rt_cfg_kind_name(int32_t kind)
{
    switch (kind) {
    case RM_GEOTECH_ERR_CFG_UNKNOWN_KEY: return "UnknownKey";
    case RM_GEOTECH_ERR_CFG_UNKNOWN_SET: return "UnknownSet";
    case RM_GEOTECH_ERR_CFG_BAD_NUMBER: return "BadNumber";
    case RM_GEOTECH_ERR_CFG_OUT_OF_RANGE: return "OutOfRange";
    case RM_GEOTECH_ERR_CFG_NEGATIVE_STD_DEV: return "NegativeStdDev";
    case RM_GEOTECH_ERR_CFG_BAD_SYNTAX: return "BadSyntax";
    case RM_GEOTECH_ERR_CFG_TOO_DEEP: return "TooDeep";
    case RM_GEOTECH_ERR_CFG_DUPLICATE_KEY: return "DuplicateKey";
    case RM_GEOTECH_ERR_CFG_DUPLICATE_SECTION: return "DuplicateSection";
    case RM_GEOTECH_ERR_CFG_NOT_SUPPORTED: return "NotSupported";
    default: return "Other";
    }
}

/* LAST_ERROR(): the kind, the argument and the reason of the last error of a function. */
int core_last_error(const xarg *a, int na, xret *r)
{
    (void)a;
    (void)na;
    if (!rt_ret_alloc(r, 1, 3)) {
        return XL_VALUE;
    }
    rt_set_num(r, 0, (double)rt_last_detail.kind);
    rt_set_str(r, 1, rt_last_detail.argument);
    rt_set_str(r, 2, rt_last_detail.reason);
    return XL_OK;
}

/* SETTINGS_FROM_FILE(path): apply the config text of a file to the default; the C library parses it. */
int core_settings_from_file(const xarg *a, int na, xret *r)
{
    FILE *f;
    char *text;
    long size;
    size_t applied = 0;
    int32_t st;
    (void)na;
    if (a[0].kind != XA_STR || rt_settings_global() == NULL) {
        return XL_VALUE;
    }
    f = fopen(a[0].str, "rb");
    if (f == NULL) {
        return XL_VALUE;
    }
    fseek(f, 0, SEEK_END);
    size = ftell(f);
    fseek(f, 0, SEEK_SET);
    if (size < 0 || size > 1000000) {
        fclose(f);
        return XL_VALUE;
    }
    text = (char *)calloc((size_t)size + 1, 1);
    if (text == NULL || fread(text, 1, (size_t)size, f) != (size_t)size) {
        free(text);
        fclose(f);
        return XL_VALUE;
    }
    fclose(f);
    st = rm_geotech_settings_apply_yaml(rt_settings_global(), text, (size_t)size, &applied, &rt_last_detail);
    free(text);
    return st != RM_GEOTECH_OK ? rt_map(st, &rt_last_detail) : rt_ret_num(r, (double)applied);
}

/* SETTINGS_FROM_ENV(): apply each variable RICEMATH_GEOTECH_*; the C library reads the name and the value. */
int core_settings_from_env(const xarg *a, int na, xret *r)
{
    char **e;
    double used_count = 0;
    (void)a;
    (void)na;
    if (rt_settings_global() == NULL) {
        return XL_VALUE;
    }
    for (e = environ; e != NULL && *e != NULL; e++) {
        const char *eq = strchr(*e, '=');
        int32_t used = 0;
        int32_t st;
        if (eq == NULL) {
            continue;
        }
        st = rm_geotech_settings_apply_env_var(rt_settings_global(), *e, (size_t)(eq - *e), eq + 1, strlen(eq + 1),
                                               &used, &rt_last_detail);
        if (st != RM_GEOTECH_OK) {
            return rt_map(st, &rt_last_detail);
        }
        used_count += used != 0;
    }
    return rt_ret_num(r, used_count);
}

/* SETTINGS_DESCRIBE(): one row for each field: key, unit, citation, locator, text. */
int core_settings_describe(const xarg *a, int na, xret *r)
{
    size_t count = rm_geotech_settings_info_count();
    size_t i;
    int32_t f;
    (void)a;
    (void)na;
    if (!rt_ret_alloc(r, (int)count, 5)) {
        return XL_VALUE;
    }
    for (i = 0; i < count; i++) {
        for (f = 0; f < 5; f++) {
            char buf[512];
            size_t needed = 0;
            int32_t exact = 0;
            memset(buf, 0, sizeof buf);
            if (rm_geotech_settings_info(i, f, buf, sizeof buf - 1, &needed, &exact, &rt_last_detail) != RM_GEOTECH_OK) {
                rt_ret_free(r);
                return XL_VALUE;
            }
            rt_set_str(r, (int)i * 5 + f, buf);
        }
    }
    return XL_OK;
}
