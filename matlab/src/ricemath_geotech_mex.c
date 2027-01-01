/* MEX gateway of the MATLAB / Octave package ricemath.geotech.
 * One entry point: ricemath_geotech_mex(operation, ...). The files of +ricemath/+geotech call it.
 * The calculation is in the C library (capi/include/ricemath_geotech.h); this file only moves data. */
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <math.h>
#include "mex.h"
#include "ricemath_geotech.h"

typedef struct {
    const char* name;
    const char* args;
    int n;
    int has_with;
    int32_t (*plain)(const void*, const double*, double*, rm_geotech_detail*);
    int32_t (*uncertain)(const void*, const rm_geotech_measured*, rm_geotech_uncertain*, rm_geotech_detail*);
    int u_settings;
    int32_t (*propagate)(const void*, const double*, const double*, const double*, rm_geotech_uncertain*, double*, rm_geotech_detail*);
    int prop_settings;
    const char* prop_key; /* not empty: the propagate form has one more input, the setting of this name, first */
} rm_entry;

typedef struct {
    int code;
    const char* name;
} rm_kind;

typedef int32_t (*rm_rec_fn)(const void*, const mxArray**, mxArray**, rm_geotech_detail*);

/* A function with an array, text, choice or record input or result (src/records.inc). `n` is the number of
 * measured inputs of the uncertain forms; `nextra` whole numbers follow them (for example the shape). */
typedef struct {
    const char* name;
    const char* args;
    int n_in;
    int has_with;
    rm_rec_fn fn;
    int n;
    int nextra;
    int32_t (*uncertain)(const void*, const rm_geotech_measured*, rm_geotech_uncertain*, rm_geotech_detail*);
    int u_settings;
    int32_t (*propagate)(const void*, const double*, const double*, const double*, rm_geotech_uncertain*, double*, rm_geotech_detail*);
    int prop_settings;
} rm_rentry;

/* The whole numbers that follow the measured inputs of an uncertain call. */
static double rm_extra[4];

#include "../generated/table.inc"

#define MAXN 32

static void fail_arg(const char* kind, const char* arg, const char* reason);
static char* text_of(const mxArray* a, const char* arg);

#include "records.inc"
#include "../generated/records.inc"

static void fail(int32_t st, const rm_geotech_detail* d, const char* where) {
    char id[96];
    const char* kind = "internal";
    for (int i = 0; i < KINDS_LEN; i++) {
        if (KINDS[i].code == st) {
            kind = KINDS[i].name;
            break;
        }
    }
    snprintf(id, sizeof id, "ricemath:geotech:%s", kind);
    const char* reason = (d && d->reason[0]) ? d->reason : kind;
    if (d && d->line) {
        mexErrMsgIdAndTxt(id, "%s%s: %s (line %u)", where, d->argument, reason, (unsigned)d->line);
    }
    mexErrMsgIdAndTxt(id, "%s%s: %s", where, d ? d->argument : "", reason);
}

static void fail_arg(const char* kind, const char* arg, const char* reason) {
    char id[96];
    snprintf(id, sizeof id, "ricemath:geotech:%s", kind);
    mexErrMsgIdAndTxt(id, "%s: %s", arg, reason);
}

static char* text_of(const mxArray* a, const char* arg) {
    if (!mxIsChar(a)) {
        fail_arg("bad_utf8", arg, "a text is needed");
    }
    return mxArrayToString(a);
}

static const rm_entry* find(const char* name) {
    for (int i = 0; i < TABLE_LEN; i++) {
        if (strcmp(TABLE[i].name, name) == 0) {
            return &TABLE[i];
        }
    }
    fail_arg("unavailable", name, "unknown function");
    return 0;
}

static const rm_rentry* find_rec(const char* name) {
    for (int i = 0; i < RECS_LEN; i++) {
        if (strcmp(RECS[i].name, name) == 0) {
            return &RECS[i];
        }
    }
    fail_arg("unavailable", name, "unknown function");
    return 0;
}

/* The uncertain forms of a function of either table. */
typedef struct {
    int n;
    int nextra;
    int32_t (*uncertain)(const void*, const rm_geotech_measured*, rm_geotech_uncertain*, rm_geotech_detail*);
    int u_settings;
    int32_t (*propagate)(const void*, const double*, const double*, const double*, rm_geotech_uncertain*, double*, rm_geotech_detail*);
    int prop_settings;
    int prop_n; /* number of inputs of the propagate form */
} rm_view;

static rm_view view_of(const char* name) {
    for (int i = 0; i < TABLE_LEN; i++) {
        if (strcmp(TABLE[i].name, name) == 0) {
            rm_view v = {TABLE[i].n, 0, TABLE[i].uncertain, TABLE[i].u_settings, TABLE[i].propagate, TABLE[i].prop_settings,
                         TABLE[i].n + (TABLE[i].prop_key[0] ? 1 : 0)};
            return v;
        }
    }
    const rm_rentry* r = find_rec(name);
    rm_view v = {r->n, r->nextra, r->uncertain, r->u_settings, r->propagate, r->prop_settings, r->n};
    return v;
}

/* A settings block of the caller: copy it to aligned memory. */
static void* settings_copy(const mxArray* a) {
    size_t size = rm_geotech_settings_size();
    if (!mxIsUint8(a) || mxGetNumberOfElements(a) != size) {
        fail_arg("length", "settings", "not a settings value (made by ricemath.geotech.settings)");
    }
    if (rm_geotech_settings_align() > 16) {
        fail_arg("misaligned", "settings", "alignment is too large");
    }
    void* p = mxCalloc(size + 16, 1);
    memcpy(p, mxGetData(a), size);
    return p;
}

static mxArray* settings_out(const void* p) {
    size_t size = rm_geotech_settings_size();
    mxArray* r = mxCreateNumericMatrix((mwSize)size, 1, mxUINT8_CLASS, mxREAL);
    memcpy(mxGetData(r), p, size);
    return r;
}

static void* aligned_block(void) {
    return mxCalloc(rm_geotech_settings_size() + 16, 1);
}

static void need_args(int nrhs, int n, const char* op) {
    if (nrhs < n) {
        fail_arg("length", op, "too few arguments");
    }
}

/* Broadcast: the shape of the result from the arrays; a one-element array is used for all. */
static const mxArray* shape_of(const mxArray** arr, int n, size_t* len) {
    const mxArray* shape = 0;
    *len = 1;
    for (int i = 0; i < n; i++) {
        if (!mxIsDouble(arr[i]) || mxIsComplex(arr[i])) {
            fail_arg("not_finite", "arguments", "a real number is needed");
        }
        size_t k = mxGetNumberOfElements(arr[i]);
        if (k != 1) {
            if (shape && k != *len) {
                fail_arg("length", "arguments", "arrays have different sizes");
            }
            if (!shape) {
                shape = arr[i];
                *len = k;
            }
        }
    }
    return shape;
}

static mxArray* new_like(const mxArray* shape) {
    if (shape) {
        return mxCreateNumericArray(mxGetNumberOfDimensions(shape), mxGetDimensions(shape), mxDOUBLE_CLASS, mxREAL);
    }
    return mxCreateDoubleMatrix(1, 1, mxREAL);
}

static void check_len(const mxArray* a, size_t n, const char* arg) {
    if (!mxIsDouble(a) || mxGetNumberOfElements(a) != n) {
        fail_arg("length", arg, "wrong number of elements");
    }
}

/* The settings of a call: the block of the caller, or the defaults when the function takes settings. */
static void* settings_for(const mxArray* a, int has_with) {
    if (!has_with) {
        if (!mxIsEmpty(a)) {
            fail_arg("unavailable", "settings", "this function does not use settings");
        }
        return 0;
    }
    if (mxIsEmpty(a)) {
        void* s = aligned_block();
        rm_geotech_detail d;
        memset(&d, 0, sizeof d);
        int32_t st = rm_geotech_settings_default(s, &d);
        if (st) {
            fail(st, &d, "");
        }
        return s;
    }
    return settings_copy(a);
}

static void op_record(int nlhs, mxArray** plhs, int nrhs, const mxArray** prhs) {
    char* name = text_of(prhs[1], "name");
    const rm_rentry* e = find_rec(name);
    need_args(nrhs, 3 + e->n_in, "arguments");
    void* s = settings_for(prhs[2], e->has_with);
    rm_geotech_detail d;
    memset(&d, 0, sizeof d);
    mxArray* out = 0;
    int32_t st = e->fn(s, prhs + 3, &out, &d);
    if (st) {
        fail(st, &d, "");
    }
    plhs[0] = out;
    (void)nlhs;
}

static void op_plain(int nlhs, mxArray** plhs, int nrhs, const mxArray** prhs) {
    char* name = text_of(prhs[1], "name");
    const rm_entry* e = find(name);
    need_args(nrhs, 3 + e->n, "arguments");
    void* s = 0;
    if (e->has_with) {
        if (mxIsEmpty(prhs[2])) {
            s = aligned_block();
            rm_geotech_detail d;
            memset(&d, 0, sizeof d);
            int32_t st = rm_geotech_settings_default(s, &d);
            if (st) {
                fail(st, &d, "");
            }
        } else {
            s = settings_copy(prhs[2]);
        }
    } else if (!mxIsEmpty(prhs[2])) {
        fail_arg("unavailable", "settings", "this function does not use settings");
    }
    size_t len;
    const mxArray* shape = shape_of(prhs + 3, e->n, &len);
    mxArray* out = new_like(shape);
    double* o = mxGetPr(out);
    for (size_t k = 0; k < len; k++) {
        double a[MAXN];
        for (int i = 0; i < e->n; i++) {
            const mxArray* x = prhs[3 + i];
            a[i] = mxGetPr(x)[mxGetNumberOfElements(x) == 1 ? 0 : k];
        }
        rm_geotech_detail d;
        memset(&d, 0, sizeof d);
        int32_t st = e->plain(s, a, &o[k], &d);
        if (st) {
            char where[48] = "";
            if (len > 1) {
                snprintf(where, sizeof where, "element %lu, ", (unsigned long)(k + 1));
            }
            fail(st, &d, where);
        }
    }
    plhs[0] = out;
    (void)nlhs;
}

static void op_uncertain(int nlhs, mxArray** plhs, int nrhs, const mxArray** prhs) {
    char* name = text_of(prhs[1], "name");
    rm_view v0 = view_of(name);
    const rm_view* e = &v0;
    if (!e->uncertain) {
        fail_arg("unavailable", name, "this function has no uncertain form");
    }
    need_args(nrhs, 3 + 2 * e->n + e->nextra, "arguments");
    for (int i = 0; i < e->nextra; i++) {
        rm_extra[i] = scal(prhs[3 + 2 * e->n + i], "choice");
    }
    void* s = 0;
    if (e->u_settings) {
        s = settings_copy(prhs[2]);
    }
    size_t len;
    const mxArray* shape = shape_of(prhs + 3, 2 * e->n, &len);
    mxArray* val = new_like(shape);
    mxArray* sdv = new_like(shape);
    mxArray* wk = new_like(shape);
    char first[40] = "";
    for (size_t k = 0; k < len; k++) {
        rm_geotech_measured m[MAXN];
        for (int i = 0; i < e->n; i++) {
            const mxArray* v = prhs[3 + 2 * i];
            const mxArray* sd = prhs[4 + 2 * i];
            m[i].value = mxGetPr(v)[mxGetNumberOfElements(v) == 1 ? 0 : k];
            m[i].std_dev = mxGetPr(sd)[mxGetNumberOfElements(sd) == 1 ? 0 : k];
        }
        rm_geotech_uncertain r;
        rm_geotech_detail d;
        memset(&d, 0, sizeof d);
        int32_t st = e->uncertain(s, m, &r, &d);
        if (st) {
            fail(st, &d, "");
        }
        mxGetPr(val)[k] = r.value;
        mxGetPr(sdv)[k] = r.std_dev;
        mxGetPr(wk)[k] = r.warning_kind;
        if (r.warning_kind && !first[0]) {
            snprintf(first, sizeof first, "%s", r.warning_input);
        }
    }
    plhs[0] = val;
    if (nlhs > 1) plhs[1] = sdv;
    if (nlhs > 2) plhs[2] = wk;
    if (nlhs > 3) plhs[3] = mxCreateString(first);
}

static void op_propagate(int nlhs, mxArray** plhs, int nrhs, const mxArray** prhs) {
    char* name = text_of(prhs[1], "name");
    rm_view v0 = view_of(name);
    const rm_view* e = &v0;
    if (!e->propagate) {
        fail_arg("unavailable", name, "this function has no propagate form");
    }
    need_args(nrhs, 6 + e->nextra, "arguments");
    for (int i = 0; i < e->nextra; i++) {
        rm_extra[i] = scal(prhs[6 + i], "choice");
    }
    void* s = e->prop_settings ? settings_copy(prhs[2]) : 0;
    check_len(prhs[3], (size_t)e->prop_n, "values");
    check_len(prhs[4], (size_t)e->prop_n, "std_devs");
    double* rowwise = 0;
    if (!mxIsEmpty(prhs[5])) {
        check_len(prhs[5], (size_t)e->prop_n * (size_t)e->prop_n, "correlation");
        const double* corr = mxGetPr(prhs[5]);
        /* MATLAB stores by column; the library reads row by row. */
        rowwise = mxCalloc((size_t)e->prop_n * (size_t)e->prop_n, sizeof(double));
        for (int i = 0; i < e->prop_n; i++) {
            for (int j = 0; j < e->prop_n; j++) {
                rowwise[i * e->prop_n + j] = corr[j * e->prop_n + i];
            }
        }
    }
    rm_geotech_uncertain r;
    rm_geotech_detail d;
    memset(&d, 0, sizeof d);
    mxArray* grad = mxCreateDoubleMatrix((mwSize)e->prop_n, 1, mxREAL);
    int32_t st = e->propagate(s, mxGetPr(prhs[3]), mxGetPr(prhs[4]), rowwise, &r, mxGetPr(grad), &d);
    if (st) {
        fail(st, &d, "");
    }
    plhs[0] = mxCreateDoubleScalar(r.value);
    if (nlhs > 1) plhs[1] = mxCreateDoubleScalar(r.std_dev);
    if (nlhs > 2) plhs[2] = mxCreateDoubleScalar(r.warning_kind);
    if (nlhs > 3) plhs[3] = mxCreateString(r.warning_input);
    if (nlhs > 4) plhs[4] = grad;
}

/* Keep integer inputs intact until the C library validates the exact fraction. */
static int64_t fraction_integer(const mxArray* a, const char* arg) {
    if (mxIsComplex(a) || mxGetNumberOfElements(a) != 1) {
        fail_arg("bad_number", arg, "one real integer is needed");
    }
    if (mxIsInt64(a)) {
        return *(const int64_t*)mxGetData(a);
    }
    if (!mxIsDouble(a)) {
        fail_arg("bad_number", arg, "a double or int64 integer is needed");
    }
    double v = mxGetScalar(a);
    if (!isfinite(v) || v != floor(v) || fabs(v) > 0x1p53) {
        fail_arg("bad_number", arg, "an exact integer of magnitude at most 2^53 is needed");
    }
    return (int64_t)v;
}

static void op_settings(const char* op, int nlhs, mxArray** plhs, int nrhs, const mxArray** prhs) {
    rm_geotech_detail d;
    memset(&d, 0, sizeof d);
    int32_t st = 0;
    if (strcmp(op, "settings_default") == 0) {
        void* p = aligned_block();
        st = rm_geotech_settings_default(p, &d);
        if (st) fail(st, &d, "");
        plhs[0] = settings_out(p);
        return;
    }
    if (strcmp(op, "settings_info") == 0) {
        size_t n = rm_geotech_settings_info_count();
        mxArray* c = mxCreateCellMatrix((mwSize)n, 6);
        for (size_t i = 0; i < n; i++) {
            for (int f = 0; f < 5; f++) {
                size_t need = 0;
                char buf[512];
                int32_t ex = 0;
                st = rm_geotech_settings_info(i, f, buf, sizeof buf, &need, &ex, &d);
                if (st) fail(st, &d, "");
                mxSetCell(c, (mwIndex)(i + (size_t)f * n), mxCreateString(buf));
                if (f == 0) {
                    mxSetCell(c, (mwIndex)(i + 5 * n), mxCreateDoubleScalar(ex));
                }
            }
        }
        plhs[0] = c;
        return;
    }
    need_args(nrhs, 2, op);
    void* p = settings_copy(prhs[1]);
    if (strcmp(op, "settings_yaml") == 0) {
        size_t need = 0;
        rm_geotech_settings_yaml(p, 0, 0, &need, &d);
        char* buf = mxCalloc(need + 1, 1);
        st = rm_geotech_settings_yaml(p, buf, need, &need, &d);
        if (st) fail(st, &d, "");
        plhs[0] = mxCreateString(buf);
    } else if (strcmp(op, "settings_fingerprint") == 0) {
        uint64_t v = 0;
        st = rm_geotech_settings_fingerprint(p, &v, &d);
        if (st) fail(st, &d, "");
        char hex[24];
        snprintf(hex, sizeof hex, "%016llx", (unsigned long long)v);
        plhs[0] = mxCreateString(hex);
    } else if (strcmp(op, "settings_validate") == 0) {
        st = rm_geotech_settings_validate(p, &d);
        if (st) fail(st, &d, "");
        plhs[0] = mxCreateDoubleScalar(1);
    } else if (strcmp(op, "settings_get") == 0) {
        need_args(nrhs, 3, op);
        char* key = text_of(prhs[2], "key");
        rm_geotech_measured m;
        st = rm_geotech_settings_get(p, key, strlen(key), &m, &d);
        if (st) fail(st, &d, "");
        plhs[0] = mxCreateDoubleScalar(m.value);
        if (nlhs > 1) plhs[1] = mxCreateDoubleScalar(m.std_dev);
    } else if (strcmp(op, "settings_set") == 0) {
        need_args(nrhs, 4, op);
        char* key = text_of(prhs[2], "key");
        double sd = nrhs > 4 ? mxGetScalar(prhs[4]) : 0.0;
        st = rm_geotech_settings_set(p, key, strlen(key), mxGetScalar(prhs[3]), sd, &d);
        if (st) fail(st, &d, "");
        plhs[0] = settings_out(p);
    } else if (strcmp(op, "settings_set_fraction") == 0) {
        need_args(nrhs, 5, op);
        char* key = text_of(prhs[2], "key");
        int64_t num = fraction_integer(prhs[3], "num");
        int64_t den = fraction_integer(prhs[4], "den");
        st = rm_geotech_settings_set_fraction(p, key, strlen(key), num, den, &d);
        if (st) fail(st, &d, "");
        plhs[0] = settings_out(p);
    } else if (strcmp(op, "settings_set_named") == 0) {
        need_args(nrhs, 4, op);
        char* key = text_of(prhs[2], "key");
        char* set = text_of(prhs[3], "set");
        st = rm_geotech_settings_set_named(p, key, strlen(key), set, strlen(set), &d);
        if (st) fail(st, &d, "");
        plhs[0] = settings_out(p);
    } else if (strcmp(op, "settings_apply_yaml") == 0 || strcmp(op, "settings_apply_env_text") == 0) {
        need_args(nrhs, 3, op);
        char* text = text_of(prhs[2], "text");
        size_t applied = 0;
        st = strcmp(op, "settings_apply_yaml") == 0
                 ? rm_geotech_settings_apply_yaml(p, text, strlen(text), &applied, &d)
                 : rm_geotech_settings_apply_env_text(p, text, strlen(text), &applied, &d);
        if (st) fail(st, &d, "");
        plhs[0] = settings_out(p);
        if (nlhs > 1) plhs[1] = mxCreateDoubleScalar((double)applied);
    } else if (strcmp(op, "settings_apply_env_var") == 0) {
        need_args(nrhs, 4, op);
        char* name = text_of(prhs[2], "name");
        char* value = text_of(prhs[3], "value");
        int32_t used = 0;
        st = rm_geotech_settings_apply_env_var(p, name, strlen(name), value, strlen(value), &used, &d);
        if (st) fail(st, &d, "");
        plhs[0] = settings_out(p);
        if (nlhs > 1) plhs[1] = mxCreateDoubleScalar(used);
    } else {
        fail_arg("unavailable", op, "unknown operation");
    }
}

void mexFunction(int nlhs, mxArray* plhs[], int nrhs, const mxArray* prhs[]) {
    if (nrhs < 1 || !mxIsChar(prhs[0])) {
        fail_arg("unavailable", "operation", "an operation name is needed");
    }
    char* op = mxArrayToString(prhs[0]);
    if (strcmp(op, "names") == 0) {
        mxArray* c = mxCreateCellMatrix(TABLE_LEN, 1);
        for (int i = 0; i < TABLE_LEN; i++) {
            mxSetCell(c, i, mxCreateString(TABLE[i].name));
        }
        plhs[0] = c;
    } else if (strcmp(op, "arity") == 0) {
        need_args(nrhs, 2, op);
        const rm_entry* e = find(mxArrayToString(prhs[1]));
        double v[4] = {(double)e->n, (e->has_with || e->u_settings || e->prop_settings) ? 1.0 : 0.0,
                       e->uncertain != 0, e->propagate != 0};
        plhs[0] = mxCreateDoubleMatrix(1, 4, mxREAL);
        memcpy(mxGetPr(plhs[0]), v, sizeof v);
        if (nlhs > 1) {
            plhs[1] = mxCreateString(e->args);
        }
        if (nlhs > 2) {
            plhs[2] = mxCreateString(e->prop_key); /* the setting that is the first input of the propagate form, or empty */
        }
    } else if (strcmp(op, "record_names") == 0) {
        mxArray* c = mxCreateCellMatrix(RECS_LEN, 1);
        for (int i = 0; i < RECS_LEN; i++) {
            mxSetCell(c, i, mxCreateString(RECS[i].name));
        }
        plhs[0] = c;
    } else if (strcmp(op, "record_arity") == 0) {
        need_args(nrhs, 2, op);
        const rm_rentry* e = find_rec(mxArrayToString(prhs[1]));
        double v[5] = {(double)e->n_in, (e->has_with || e->u_settings || e->prop_settings) ? 1.0 : 0.0,
                       e->uncertain != 0, e->propagate != 0, (double)e->n};
        plhs[0] = mxCreateDoubleMatrix(1, 5, mxREAL);
        memcpy(mxGetPr(plhs[0]), v, sizeof v);
        if (nlhs > 1) {
            plhs[1] = mxCreateString(e->args);
        }
    } else if (strcmp(op, "record") == 0) {
        need_args(nrhs, 3, op);
        op_record(nlhs, plhs, nrhs, prhs);
    } else if (strcmp(op, "plain") == 0) {
        need_args(nrhs, 3, op);
        op_plain(nlhs, plhs, nrhs, prhs);
    } else if (strcmp(op, "uncertain") == 0) {
        need_args(nrhs, 3, op);
        op_uncertain(nlhs, plhs, nrhs, prhs);
    } else if (strcmp(op, "propagate") == 0) {
        need_args(nrhs, 3, op);
        op_propagate(nlhs, plhs, nrhs, prhs);
    } else if (strncmp(op, "settings_", 9) == 0) {
        op_settings(op, nlhs, plhs, nrhs, prhs);
    } else {
        fail_arg("unavailable", op, "unknown operation");
    }
}
