/* Host test program: runs the core of the add-in without Excel.
   Usage: host_test <repository root>   or   host_test --example (prints the example of the user page). */
#include <math.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include "xll.h"

static int failures;
static int batch_rows;

static void fail(const char *what, const char *name)
{
    printf("FAIL %s: %s\n", what, name);
    failures++;
}

static const xl_udf *find(const char *c_name)
{
    int i;
    size_t n = strlen(c_name);
    for (i = 0; i < xl_udf_count; i++) {
        const char *s = xl_udfs[i].c_name;
        if (strncmp(s, c_name, n) == 0 && (s[n] == 0 || s[n] == ' ')) {
            return &xl_udfs[i];
        }
    }
    return NULL;
}

static xarg num(double v)
{
    xarg a;
    memset(&a, 0, sizeof a);
    a.kind = XA_NUM;
    a.num = v;
    return a;
}

static xarg text(const char *s)
{
    xarg a;
    memset(&a, 0, sizeof a);
    a.kind = XA_STR;
    a.str = s;
    a.len = strlen(s);
    return a;
}

static int close_to(double got, double want)
{
    return fabs(got - want) <= 1e-9 * fabs(want) + 1e-300;
}

/* Given a soil oracle row, the batch form must replay it as a column range. */
static void replay_batch(const char *name, const xarg *plain, int n, double want)
{
    char batch_name[128];
    const xl_udf *u;
    xarg a[4];
    double cells[3][2];
    xret r;
    int k, rc;
    snprintf(batch_name, sizeof batch_name, "%s_batch", name);
    u = find(batch_name);
    if (u == NULL) return;
    batch_rows++;
    for (k = 0; k < n; k++) {
        memset(&a[k], 0, sizeof a[k]);
        cells[k][0] = cells[k][1] = plain[k].num;
        a[k].kind = XA_RANGE;
        a[k].rows = 1;
        a[k].cols = 2;
        a[k].data = cells[k];
    }
    rt_ret_init(&r);
    rc = u->core(a, n, &r);
    if (rc != XL_OK || r.rows != 2 || r.cols != 1 ||
        !close_to(r.cells[0].num, want) || !close_to(r.cells[1].num, want)) {
        fail("batch replay", batch_name);
    }
    rt_ret_free(&r);
    {
        XLOPER12 ranges[3], excel_cells[3][2];
        LPXLOPER12 args[3], result;
        memset(ranges, 0, sizeof ranges);
        memset(excel_cells, 0, sizeof excel_cells);
        for (k = 0; k < n; k++) {
            excel_cells[k][0].xltype = excel_cells[k][1].xltype = xltypeNum;
            excel_cells[k][0].val.num = excel_cells[k][1].val.num = plain[k].num;
            ranges[k].xltype = xltypeMulti;
            ranges[k].val.array.rows = 1;
            ranges[k].val.array.columns = 2;
            ranges[k].val.array.lparray = excel_cells[k];
            args[k] = &ranges[k];
        }
        result = xl_call((int)(u - xl_udfs), args, n);
        if ((result->xltype & 0x0FFF) != xltypeMulti || result->val.array.rows != 2 ||
            result->val.array.columns != 1 ||
            !close_to(result->val.array.lparray[1].val.num, want)) {
            fail("batch Excel range conversion", batch_name);
        }
        xlAutoFree12(result);
    }
    if (u->max_args > n) {
        a[n] = text("geotech:\n");
        rc = u->core(a, n + 1, &r);
        if (rc != XL_OK || r.rows != 2 || !close_to(r.cells[1].num, want)) {
            fail("batch settings", batch_name);
        }
        rt_ret_free(&r);
        {
            char settings[128];
            const xl_udf *scalar = find(name);
            xarg single[4];
            double changed;
            for (k = 0; k < n; k++) single[k] = plain[k];
            snprintf(settings, sizeof settings, "geotech:\n  unit_weight_water: %.17g\n", want);
            single[n] = a[n] = text(settings);
            rc = scalar->core(single, n + 1, &r);
            if (rc != XL_OK) {
                fail("batch reference settings", batch_name);
            } else {
                changed = r.cells[0].num;
                rt_ret_free(&r);
                rc = u->core(a, n + 1, &r);
                if (rc != XL_OK || r.rows != 2 || !close_to(r.cells[1].num, changed)) {
                    fail("batch changed settings", batch_name);
                }
            }
            rt_ret_free(&r);
        }
    }
    if (n > 1) {
        a[n - 1].cols = 1;
        rc = u->core(a, n, &r);
        if (rc != XL_VALUE) fail("batch length mismatch", batch_name);
        rt_ret_free(&r);
        a[n - 1].cols = 2;
    }
    cells[0][1] = NAN;
    rc = u->core(a, n, &r);
    if (rc != XL_NUM) fail("batch invalid element", batch_name);
    rt_ret_free(&r);
    cells[0][1] = plain[0].num;
    a[0].rows = 0;
    rc = u->core(a, n, &r);
    if (rc != XL_VALUE) fail("batch empty range", batch_name);
    rt_ret_free(&r);
    a[0].rows = -1;
    rc = u->core(a, n, &r);
    if (rc != XL_VALUE) fail("batch negative range", batch_name);
    rt_ret_free(&r);
    a[0].rows = a[0].cols = -1;
    rc = u->core(a, n, &r);
    if (rc != XL_VALUE) fail("batch negative dimensions", batch_name);
    rt_ret_free(&r);
    a[0].rows = 1048577;
    a[0].cols = 1;
    rc = u->core(a, n, &r);
    if (rc != XL_VALUE) fail("batch too large", batch_name);
    rt_ret_free(&r);
    rc = u->core(plain, n, &r);
    if (rc != XL_OK || r.rows != 1 || r.cols != 1 || !close_to(r.cells[0].num, want)) {
        fail("batch scalar input", batch_name);
    }
    rt_ret_free(&r);
}

static void batch_coverage(void)
{
    const char *names[] = {"critical_hydraulic_gradient_batch", "darcy_velocity_batch",
        "effective_vertical_stress_batch", "mohr_coulomb_shear_strength_batch",
        "unit_weight_dry_batch", "unit_weight_saturated_batch", "void_ratio_from_porosity_batch"};
    size_t k;
    for (k = 0; k < sizeof names / sizeof names[0]; k++) {
        if (find(names[k]) == NULL) fail("batch coverage", names[k]);
    }
}

static void replay_file(const char *root, const char *file, int *done, int *skipped)
{
    char path[512], line[65536];
    FILE *f;
    snprintf(path, sizeof path, "%s/tests/data/%s", root, file);
    f = fopen(path, "r");
    if (f == NULL) {
        fail("cannot read", path);
        return;
    }
    while (fgets(line, sizeof line, f) != NULL) {
        char *name = strtok(line, "\t"), *inputs = strtok(NULL, "\t"), *value = strtok(NULL, "\t");
        const xl_udf *u;
        xarg a[32];
        xret r;
        int n = 0, nn = 0, k, rc;
        char *tok, *save = NULL;
        if (name == NULL || inputs == NULL || value == NULL || strcmp(name, "name") == 0) {
            continue;
        }
        u = find(name);
        for (k = 0; u != NULL && u->kinds[k]; k++) {
            nn += u->kinds[k] == 'n';
        }
        for (tok = strtok_r(inputs, ";", &save); tok != NULL && n < 32; tok = strtok_r(NULL, ";", &save)) {
            a[n++] = num(strtod(tok, NULL));
        }
        if (u == NULL || nn != n || strpbrk(u->kinds, "irts") != NULL) {
            (*skipped)++;
            continue;
        }
        rt_ret_init(&r);
        rc = u->core(a, n, &r);
        if (rc != XL_OK || r.rows * r.cols < 1 || !close_to(r.cells[0].num, strtod(value, NULL))) {
            fail("replay", name);
        }
        replay_batch(name, a, n, strtod(value, NULL));
        (*done)++;
        rt_ret_free(&r);
    }
    fclose(f);
}

static void invalid_all(void)
{
    int i;
    for (i = 0; i < xl_udf_count; i++) {
        const xl_udf *u = &xl_udfs[i];
        xarg a[32];
        double nan_cell = NAN;
        xret r;
        int k, rc;
        if (u->max_args == 0) {
            continue; /* no input to make invalid */
        }
        for (k = 0; k < u->max_args; k++) {
            char kd = u->kinds[k];
            if (kd == 's') {
                a[k] = text(u->bad_text[0] ? u->bad_text : "geotech:\n  no.such: 1\n");
            } else if (kd == 'r' || kd == 't') {
                memset(&a[k], 0, sizeof a[k]);
                a[k].kind = XA_RANGE;
                a[k].rows = a[k].cols = 1;
                a[k].data = &nan_cell;
            } else if (kd == 'o') {
                memset(&a[k], 0, sizeof a[k]);
            } else {
                a[k] = num(NAN);
            }
        }
        rt_ret_init(&r);
        rc = u->core(a, u->max_args, &r);
        if (rc != XL_VALUE && rc != XL_NUM) {
            fail("invalid input gives no error", u->ws_name);
        }
        rt_ret_free(&r);
    }
}

static char *unescape(char *s)
{
    char *o = s, *p = s;
    for (; *p; p++) {
        if (*p == '\\' && p[1] == 'n') { *o++ = '\n'; p++; }
        else if (*p == '\\' && p[1] == 'r') { *o++ = '\r'; p++; }
        else if (*p == '\\' && p[1] == 't') { *o++ = '\t'; p++; }
        else { *o++ = *p; }
    }
    *o = 0;
    return s;
}

static void settings_cases(const char *root, int *done)
{
    char path[512], line[8192];
    FILE *f;
    snprintf(path, sizeof path, "%s/spec/config_cases.tsv", root);
    f = fopen(path, "r");
    if (f == NULL) {
        fail("cannot read", path);
        return;
    }
    while (fgets(line, sizeof line, f) != NULL) {
        char *id, *form, *txt, *expect, *checks, *nl;
        xarg a[2];
        xret r;
        int rc;
        if (line[0] == '#' || line[0] == '\n') {
            continue;
        }
        if ((nl = strchr(line, '\n')) != NULL) *nl = 0;
        id = strtok(line, "\t");
        form = strtok(NULL, "\t");
        txt = strtok(NULL, "\t");
        expect = strtok(NULL, "\t");
        checks = strtok(NULL, "\t");
        if (id == NULL || form == NULL || txt == NULL || expect == NULL) {
            continue;
        }
        unescape(txt);
        rt_ret_init(&r);
        find("settings_default")->core(a, 0, &r);
        rt_ret_free(&r);
        a[0] = text(txt);
        rc = find(strcmp(form, "yaml") == 0 ? "settings_apply_yaml" : "settings_apply_env_text")->core(a, 1, &r);
        if (strncmp(expect, "ok ", 3) == 0) {
            if (rc != XL_OK || r.cells[0].num != atof(expect + 3)) fail("settings case result", id);
        } else {
            char kind[64];
            unsigned ln = 0;
            sscanf(expect, "error %63s %u", kind, &ln);
            if (rc == XL_OK || strcmp(rt_cfg_kind_name(rt_last_detail.kind), kind) != 0 || rt_last_detail.line != ln) {
                fail("settings case error", id);
            }
        }
        rt_ret_free(&r);
        while (checks != NULL && *checks) {
            char *end = strchr(checks, ';'), key[128];
            double v, sd;
            char *eq;
            if (end) *end = 0;
            eq = strchr(checks, '=');
            if (eq != NULL) {
                size_t kl = (size_t)(eq - checks);
                memcpy(key, checks, kl);
                key[kl] = 0;
                v = strtod(eq + 1, &eq);
                sd = strtod(eq, NULL);
                a[0] = text(key);
                rt_ret_init(&r);
                if (find("settings_get")->core(a, 1, &r) != XL_OK || !close_to(r.cells[0].num, v) ||
                    !close_to(r.cells[1].num + 1.0, sd + 1.0)) {
                    fail("settings case check", id);
                }
                rt_ret_free(&r);
            }
            checks = end ? end + 1 : NULL;
        }
        (*done)++;
    }
    fclose(f);
}

static void wrapper_checks(void)
{
    XLOPER12 x, bad;
    LPXLOPER12 res, args[1];
    char type[40];
    int i;
    memset(&x, 0, sizeof x);
    x.xltype = xltypeNum;
    x.val.num = 0.25;
    args[0] = &x;
    for (i = 0; i < xl_udf_count; i++) {
        if (strcmp(xl_udfs[i].ws_name, "VOID_RATIO_FROM_POROSITY") == 0) {
            res = xl_call(i, args, 1);
            if ((res->xltype & 0x0FFF) != xltypeNum || !close_to(res->val.num, 1.0 / 3.0)) fail("xl_call", "VOID_RATIO_FROM_POROSITY");
            xlAutoFree12(res);
            xl_type_text(i, type, sizeof type);
            if (strcmp(type, "QQ") != 0) fail("type text", type);
            memset(&bad, 0, sizeof bad);
            bad.xltype = xltypeNum;
            bad.val.num = 2.0;
            args[0] = &bad;
            res = xl_call(i, args, 1);
            if ((res->xltype & 0x0FFF) != xltypeErr || res->val.err != xlerrNum) fail("xl_call error", "VOID_RATIO_FROM_POROSITY");
        }
    }
    if (xl_exports[0].fn == NULL) fail("export", "first");
}

int main(int argc, char **argv)
{
    int done = 0, skipped = 0, cases = 0;
    const char *files[] = {"soil.tsv", "bearing.tsv", "wall.tsv", "settlement.tsv", "slope.tsv", "pile.tsv",
                           "liquefaction.tsv", "slices.tsv"};
    size_t k;
    if (argc > 1 && strcmp(argv[1], "--example") == 0) {
        xarg a = num(0.25);
        xret r;
        rt_ret_init(&r);
        if (find("void_ratio_from_porosity")->core(&a, 1, &r) != XL_OK) return 1;
        printf("%.16g\n", r.cells[0].num);
        return 0;
    }
    if (argc < 2) {
        printf("usage: host_test <repository root>\n");
        return 2;
    }
    for (k = 0; k < sizeof files / sizeof files[0]; k++) replay_file(argv[1], files[k], &done, &skipped);
    batch_coverage();
    invalid_all();
    settings_cases(argv[1], &cases);
    wrapper_checks();
    printf("replayed %d rows (%d not scalar), %d batch rows, %d settings cases, %d functions, %d failures\n",
           done, skipped, batch_rows, cases, xl_udf_count, failures);
    return failures != 0 || done == 0 || batch_rows == 0 || cases == 0;
}
