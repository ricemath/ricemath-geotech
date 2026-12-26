/* The Excel glue: XLOPER12 to neutral values and back, registration and the free call. Hand-written. */
#include "xll.h"

#include <math.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#if defined(_WIN32)
#include <windows.h>
#endif

static XLOPER12 err_value = {{.err = xlerrValue}, xltypeErr};
static XLOPER12 err_num = {{.err = xlerrNum}, xltypeErr};

static char *utf16_to_utf8(const uint16_t *s, size_t n, size_t *out_len)
{
    char *o = (char *)malloc(n * 3 + 1);
    size_t i, k = 0;
    if (o == NULL) {
        return NULL;
    }
    for (i = 0; i < n; i++) {
        uint32_t c = s[i];
        if (c >= 0xD800 && c < 0xDC00 && i + 1 < n && s[i + 1] >= 0xDC00 && s[i + 1] < 0xE000) {
            c = 0x10000 + ((c - 0xD800) << 10) + (s[i + 1] - 0xDC00);
            i++;
        }
        if (c < 0x80) {
            o[k++] = (char)c;
        } else if (c < 0x800) {
            o[k++] = (char)(0xC0 | (c >> 6));
            o[k++] = (char)(0x80 | (c & 63));
        } else if (c < 0x10000) {
            o[k++] = (char)(0xE0 | (c >> 12));
            o[k++] = (char)(0x80 | ((c >> 6) & 63));
            o[k++] = (char)(0x80 | (c & 63));
        } else {
            o[k++] = (char)(0xF0 | (c >> 18));
            o[k++] = (char)(0x80 | ((c >> 12) & 63));
            o[k++] = (char)(0x80 | ((c >> 6) & 63));
            o[k++] = (char)(0x80 | (c & 63));
        }
    }
    o[k] = 0;
    *out_len = k;
    return o;
}

/* An Excel text has the length in its first unit and at most 32767 units. */
static uint16_t *utf8_to_utf16(const char *s)
{
    size_t n = strlen(s), i = 0, k = 1;
    uint16_t *o = (uint16_t *)malloc((n + 2) * sizeof(uint16_t));
    if (o == NULL) {
        return NULL;
    }
    while (i < n && k < 32767) {
        unsigned char c = (unsigned char)s[i];
        uint32_t cp;
        int more;
        if (c < 0x80) { cp = c; more = 0; }
        else if (c >= 0xF0) { cp = c & 7; more = 3; }
        else if (c >= 0xE0) { cp = c & 15; more = 2; }
        else if (c >= 0xC0) { cp = c & 31; more = 1; }
        else { cp = 0xFFFD; more = 0; }
        i++;
        while (more-- > 0 && i < n) {
            cp = (cp << 6) | ((unsigned char)s[i++] & 63);
        }
        if (cp >= 0x10000) {
            cp -= 0x10000;
            o[k++] = (uint16_t)(0xD800 + (cp >> 10));
            o[k++] = (uint16_t)(0xDC00 + (cp & 1023));
        } else {
            o[k++] = (uint16_t)cp;
        }
    }
    o[0] = (uint16_t)(k - 1);
    return o;
}

static void cell_text(const XLOPER12 *x, xarg *a)
{
    a->kind = XA_STR;
    a->str = utf16_to_utf8(x->val.str + 1, x->val.str[0], &a->len);
    if (a->str == NULL) {
        a->kind = XA_BAD;
    }
}

static void convert(const XLOPER12 *x, xarg *a, double **owned_data)
{
    uint32_t t;
    memset(a, 0, sizeof *a);
    if (x == NULL) {
        return;
    }
    t = x->xltype & 0x0FFF;
    if (t == xltypeNum) { a->kind = XA_NUM; a->num = x->val.num; }
    else if (t == xltypeInt) { a->kind = XA_NUM; a->num = (double)x->val.w; }
    else if (t == xltypeBool) { a->kind = XA_NUM; a->num = x->val.xbool ? 1.0 : 0.0; }
    else if (t == xltypeStr) { cell_text(x, a); }
    else if (t == xltypeMissing || t == xltypeNil) { a->kind = XA_MISSING; }
    else if (t == xltypeMulti) {
        int32_t n = x->val.array.rows * x->val.array.columns, i;
        double *d = (double *)malloc((size_t)(n > 0 ? n : 1) * sizeof(double));
        a->kind = d == NULL ? XA_BAD : XA_RANGE;
        for (i = 0; d != NULL && i < n; i++) {
            const XLOPER12 *c = &x->val.array.lparray[i];
            uint32_t ct = c->xltype & 0x0FFF;
            if (ct == xltypeNum) d[i] = c->val.num;
            else if (ct == xltypeInt) d[i] = (double)c->val.w;
            else if (ct == xltypeBool) d[i] = c->val.xbool ? 1.0 : 0.0;
            else { a->kind = XA_BAD; }
        }
        a->rows = x->val.array.rows;
        a->cols = x->val.array.columns;
        a->data = d;
        *owned_data = d;
    } else { a->kind = XA_BAD; }
}

static LPXLOPER12 make_error(int code)
{
    return code == XL_NUM ? &err_num : &err_value;
}

static void fill_cell(XLOPER12 *x, const xcell *c)
{
    if (c->is_str == 1 && c->str != NULL) {
        x->val.str = utf8_to_utf16(c->str);
        x->xltype = x->val.str != NULL ? xltypeStr : xltypeNil;
    } else if (c->is_str != 0) {
        x->xltype = xltypeNil;
    } else {
        x->xltype = xltypeNum;
        x->val.num = c->num;
    }
}

LPXLOPER12 xl_call(int index, LPXLOPER12 *args, int n)
{
    const xl_udf *u = &xl_udfs[index];
    xarg a[32];
    double *owned[32];
    xret r;
    LPXLOPER12 out;
    int i, rc;
    if (n > 32) {
        return make_error(XL_VALUE);
    }
    for (i = 0; i < n; i++) {
        owned[i] = NULL;
        convert(args[i], &a[i], &owned[i]);
    }
    rt_ret_init(&r);
    rc = u->core(a, n, &r);
    for (i = 0; i < n; i++) {
        if (a[i].kind == XA_STR) free((void *)a[i].str);
        free(owned[i]);
    }
    if (rc != XL_OK) {
        rt_ret_free(&r);
        return make_error(rc);
    }
    out = (LPXLOPER12)calloc(1, sizeof(XLOPER12));
    if (out == NULL) {
        rt_ret_free(&r);
        return make_error(XL_VALUE);
    }
    if (r.rows * r.cols == 1) {
        fill_cell(out, &r.cells[0]);
    } else {
        out->val.array.lparray = (XLOPER12 *)calloc((size_t)(r.rows * r.cols), sizeof(XLOPER12));
        out->val.array.rows = r.rows;
        out->val.array.columns = r.cols;
        out->xltype = xltypeMulti;
        for (i = 0; out->val.array.lparray != NULL && i < r.rows * r.cols; i++) {
            fill_cell(&out->val.array.lparray[i], &r.cells[i]);
        }
    }
    out->xltype |= xlbitDLLFree;
    rt_ret_free(&r);
    return out;
}

void xl_type_text(int index, char *buf, size_t cap)
{
    int n = xl_udfs[index].max_args, i;
    for (i = 0; i < n + 1 && (size_t)i + 1 < cap; i++) {
        buf[i] = 'Q';
    }
    buf[i] = 0;
}

XLL_EXPORT void xlAutoFree12(LPXLOPER12 x)
{
    if (x == &err_value || x == &err_num || x == NULL) {
        return;
    }
    if ((x->xltype & 0x0FFF) == xltypeMulti && x->val.array.lparray != NULL) {
        int32_t i;
        for (i = 0; i < x->val.array.rows * x->val.array.columns; i++) {
            if ((x->val.array.lparray[i].xltype & 0x0FFF) == xltypeStr) free(x->val.array.lparray[i].val.str);
        }
        free(x->val.array.lparray);
    } else if ((x->xltype & 0x0FFF) == xltypeStr) {
        free(x->val.str);
    }
    free(x);
}

#if defined(_WIN32)
typedef int(__stdcall *excel12v_fn)(int, int, int, LPXLOPER12 *, LPXLOPER12);

static excel12v_fn find_excel12v(void)
{
    HMODULE m = LoadLibraryA("XLCALL32.DLL");
    return m == NULL ? NULL : (excel12v_fn)(void *)GetProcAddress(m, "Excel12v");
}

static void text_arg(XLOPER12 *x, const char *s)
{
    x->val.str = utf8_to_utf16(s);
    x->xltype = xltypeStr;
}

/* Register each worksheet function as RICEMATH.GEOTECH.<NAME> with the macro type 1 (function). */
XLL_EXPORT int xlAutoOpen(void)
{
    excel12v_fn call = find_excel12v();
    XLOPER12 dll, vals[10], res;
    LPXLOPER12 av[11];
    int i, j;
    if (call == NULL) {
        return 0;
    }
    call(xlGetName, 0, 0, NULL, &dll);
    for (i = 0; i < xl_udf_count; i++) {
        char proc[160], type[40], name[160];
        const xl_udf *u = &xl_udfs[i];
        memset(vals, 0, sizeof vals);
        snprintf(proc, sizeof proc, "xl_%s", u->ws_name);
        snprintf(name, sizeof name, "RICEMATH.GEOTECH.%s", u->ws_name);
        xl_type_text(i, type, sizeof type);
        av[0] = &dll;
        text_arg(&vals[0], proc); text_arg(&vals[1], type); text_arg(&vals[2], name);
        text_arg(&vals[3], u->arg_names); vals[4].xltype = xltypeNum; vals[4].val.num = 1;
        text_arg(&vals[5], "Ricemath Geotech"); vals[6].xltype = xltypeMissing; vals[7].xltype = xltypeMissing;
        text_arg(&vals[8], u->help);
        for (j = 0; j < 9; j++) av[j + 1] = &vals[j];
        call(xlfRegister, 10, 0, av, &res);
        for (j = 0; j < 9; j++) { if (vals[j].xltype == xltypeStr) free(vals[j].val.str); }
    }
    call(xlFree, 1, 0, (LPXLOPER12[]){&dll}, NULL);
    return 1;
}

XLL_EXPORT int xlAutoClose(void)
{
    return 1;
}
#endif
